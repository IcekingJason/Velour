//! Fetching documents, and new versions of the program.
use std::ffi::c_void;
use windows::core::*;
use windows::Win32::Foundation::{ERROR_FILE_TOO_LARGE, E_INVALIDARG};
use windows::Win32::Globalization::{MultiByteToWideChar, CP_ACP};
use windows::Win32::Networking::WinHttp::*;

struct Handle(*mut c_void);
impl Handle {
    fn new(p: *mut c_void) -> Result<Handle> {
        if p.is_null() {
            Err(Error::from_thread())
        } else {
            Ok(Handle(p))
        }
    }
}
impl Drop for Handle {
    fn drop(&mut self) {
        unsafe {
            let _ = WinHttpCloseHandle(self.0);
        }
    }
}

const LIMIT: usize = 8 << 20;

pub fn get(url: &str) -> Result<String> {
    get_up_to(url, LIMIT)
}
/// The same for what may be longer.
pub fn get_up_to(url: &str, limit: usize) -> Result<String> {
    fetch(url, limit, |_| {}).map(|b| String::from_utf8_lossy(&b).into_owned())
}
/// The server has answered that there is no such thing.
pub fn missing(e: &Error) -> bool {
    e.code() == status(404)
}
fn status(code: u32) -> HRESULT {
    HRESULT(0x8019_0000u32 as i32 | code as i32)
}

/// What a server answered: status, the headers anyone asked about, and as much of the body as was allowed.
pub struct Response {
    pub status: u32,
    pub body: Vec<u8>,
    headers: Vec<(String, String)>,
}

impl Response {
    /// A header by name, whatever case the server wrote it in.
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers.iter().find(|(k, _)| k.eq_ignore_ascii_case(name)).map(|(_, v)| v.as_str())
    }
    /// The body as text: UTF-8 when it is, the language of the computer when it is not (GBK and the like).
    pub fn text(&self) -> String {
        decode_text(&self.body)
    }
}

/// Not more than about `limit` bytes. `so_far` hears how many there are.
pub fn fetch(url: &str, limit: usize, so_far: impl FnMut(usize)) -> Result<Vec<u8>> {
    let r = request("GET", url, &[], None, limit, &[], 5_000, 10_000, so_far)?;
    if r.status != 200 {
        return Err(Error::new(status(r.status), format!("HTTP {}", r.status)));
    }
    Ok(r.body)
}

/// A request of any method, with headers to send and headers to keep from the answer.
///
/// Addresses are `https://`; `http://` is allowed only to this computer (`127.0.0.1`, `localhost`, `::1`), for a
/// program that listens there. Times are in milliseconds: resolve, connect, send, receive.
#[allow(clippy::too_many_arguments)]
pub fn request(method: &str, url: &str, send: &[(&str, &str)], body: Option<&[u8]>, limit: usize, keep: &[&str], timeout_ms: u32, receive_ms: u32, mut so_far: impl FnMut(usize)) -> Result<Response> {
    unsafe {
        let wide: Vec<u16> = url.encode_utf16().collect();
        // A length of 0 tells WinHTTP to look for a terminating NUL, which wide does not have.
        if wide.is_empty() {
            return Err(E_INVALIDARG.into());
        }
        let mut u = URL_COMPONENTS { dwStructSize: size_of::<URL_COMPONENTS>() as u32, dwHostNameLength: u32::MAX, dwUrlPathLength: u32::MAX, ..Default::default() };
        WinHttpCrackUrl(&wide, 0, &mut u)?;
        let secure = u.nScheme == WINHTTP_INTERNET_SCHEME_HTTPS;
        let host = HSTRING::from_wide(std::slice::from_raw_parts(u.lpszHostName.0, u.dwHostNameLength as usize));
        let local = ["127.0.0.1", "localhost", "::1", "[::1]"].iter().any(|h| host.to_string_lossy().eq_ignore_ascii_case(h));
        // Nothing the shell fetches has a reason to travel unencrypted, except to a program on this computer.
        if !secure && !(u.nScheme == WINHTTP_INTERNET_SCHEME_HTTP && local) {
            return Err(E_INVALIDARG.into());
        }
        // SAFETY: the host pointer lies inside wide, which outlives this block.
        let after = u.lpszHostName.0.offset_from(wide.as_ptr()) as usize + u.dwHostNameLength as usize;
        let path = HSTRING::from_wide(&request_path(&wide[after..]));
        let agent = HSTRING::from(concat!("Velour/", env!("CARGO_PKG_VERSION")));
        let s = Handle::new(WinHttpOpen(&agent, WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, None, None, 0))?;
        WinHttpSetTimeouts(s.0, timeout_ms as i32, timeout_ms as i32, timeout_ms as i32, receive_ms as i32)?;
        // No compression: with it, reading fails on some machines, and the documents are small.
        let c = Handle::new(WinHttpConnect(s.0, &host, u.nPort, 0))?;
        let verb = HSTRING::from(method);
        let flags = if secure { WINHTTP_FLAG_SECURE } else { WINHTTP_OPEN_REQUEST_FLAGS(0) };
        let r = Handle::new(WinHttpOpenRequest(c.0, &verb, &path, None, None, std::ptr::null(), flags))?;
        if !send.is_empty() {
            let mut all = String::new();
            for (k, v) in send {
                all.push_str(k);
                all.push_str(": ");
                all.push_str(v);
                all.push_str("\r\n");
            }
            let wide: Vec<u16> = all.encode_utf16().collect();
            WinHttpAddRequestHeaders(r.0, &wide, WINHTTP_ADDREQ_FLAG_ADD | WINHTTP_ADDREQ_FLAG_REPLACE)?;
        }
        match body {
            Some(b) => WinHttpSendRequest(r.0, None, Some(b.as_ptr() as _), b.len() as u32, b.len() as u32, 0)?,
            None => WinHttpSendRequest(r.0, None, None, 0, 0, 0)?,
        }
        WinHttpReceiveResponse(r.0, std::ptr::null_mut())?;
        let (mut code, mut n) = (0u32, 4u32);
        WinHttpQueryHeaders(r.0, WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER, None, Some(&mut code as *mut _ as _), &mut n, std::ptr::null_mut())?;
        let mut headers = vec![];
        for name in keep {
            if let Some(v) = query_header(r.0, name) {
                headers.push((name.to_string(), v));
            }
        }
        let mut out = vec![];
        let mut b = [0u8; 16384];
        loop {
            let mut n = 0;
            WinHttpReadData(r.0, b.as_mut_ptr() as _, b.len() as u32, &mut n)?;
            if n == 0 {
                break;
            }
            if out.len() + n as usize > limit {
                return Err(ERROR_FILE_TOO_LARGE.into());
            }
            out.extend_from_slice(&b[..n as usize]);
            so_far(out.len());
        }
        Ok(Response { status: code, body: out, headers })
    }
}

/// One response header, by name. `None` when the server did not send it.
unsafe fn query_header(request: *mut c_void, name: &str) -> Option<String> {
    let wide: Vec<u16> = name.encode_utf16().chain(std::iter::once(0)).collect();
    let name = PCWSTR(wide.as_ptr());
    let mut len = 0u32;
    let _ = WinHttpQueryHeaders(request, WINHTTP_QUERY_CUSTOM, name, None, &mut len, std::ptr::null_mut());
    if len == 0 {
        return None;
    }
    let mut buf = vec![0u16; len as usize / 2 + 1];
    WinHttpQueryHeaders(request, WINHTTP_QUERY_CUSTOM, name, Some(buf.as_mut_ptr() as _), &mut len, std::ptr::null_mut()).ok()?;
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    Some(String::from_utf16_lossy(&buf[..end]))
}

/// Text from bytes: a byte order mark, then UTF-8, then the code page of the computer (GBK on a Chinese one).
pub fn decode_text(bytes: &[u8]) -> String {
    let bytes = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(bytes);
    if bytes.len() >= 2 && (bytes.starts_with(&[0xFF, 0xFE]) || bytes.starts_with(&[0xFE, 0xFF])) {
        let little = bytes.starts_with(&[0xFF, 0xFE]);
        let units: Vec<u16> = bytes[2..].chunks_exact(2).map(|c| if little { u16::from_le_bytes([c[0], c[1]]) } else { u16::from_be_bytes([c[0], c[1]]) }).collect();
        return String::from_utf16_lossy(&units);
    }
    if let Ok(s) = std::str::from_utf8(bytes) {
        return s.to_string();
    }
    ansi(bytes).unwrap_or_else(|| String::from_utf8_lossy(bytes).into_owned())
}

/// The system code page, without touching the caller's last error.
fn ansi(bytes: &[u8]) -> Option<String> {
    if bytes.is_empty() || bytes.len() > u32::MAX as usize {
        return None;
    }
    unsafe {
        let n = MultiByteToWideChar(CP_ACP, Default::default(), bytes, None);
        if n == 0 {
            return None;
        }
        let mut out = vec![0u16; n as usize];
        let got = MultiByteToWideChar(CP_ACP, Default::default(), bytes, Some(&mut out));
        (got > 0).then(|| String::from_utf16_lossy(&out[..got as usize]))
    }
}

/// What follows the host in a URL, as the path of a request: `:port` is dropped, a missing path
/// becomes `/` (also before a query), and the `#fragment` is never sent.
fn request_path(rest: &[u16]) -> Vec<u16> {
    let rest = rest.strip_prefix(&[b':' as u16]).map_or(rest, |r| {
        let n = r.iter().take_while(|c| (b'0' as u16..=b'9' as u16).contains(c)).count();
        &r[n..]
    });
    let rest = &rest[..rest.iter().position(|c| *c == b'#' as u16).unwrap_or(rest.len())];
    let mut out = vec![];
    if rest.first() != Some(&(b'/' as u16)) {
        out.push(b'/' as u16);
    }
    out.extend_from_slice(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    fn path(s: &str) -> String {
        String::from_utf16(&request_path(&s.encode_utf16().collect::<Vec<_>>())).unwrap()
    }
    #[test]
    fn a_missing_path_is_the_root() {
        assert_eq!(path(""), "/");
        assert_eq!(path("?ics=1"), "/?ics=1");
        assert_eq!(path(":8443"), "/");
        assert_eq!(path(":8443?x=1#f"), "/?x=1");
    }
    #[test]
    fn paths_stay_and_fragments_go() {
        assert_eq!(path("/a/b?x=1#frag"), "/a/b?x=1");
        assert_eq!(path(":443/cal.ics#top"), "/cal.ics");
    }
    #[test]
    fn only_https_is_fetched() {
        assert!(fetch("http://example.com/a", 10, |_| {}).is_err());
        assert!(fetch("", 10, |_| {}).is_err());
    }
    #[test]
    fn text_falls_back_from_markers_to_utf8_to_the_code_page() {
        assert_eq!(decode_text(b"\xEF\xBB\xBFhello"), "hello");
        assert_eq!(decode_text(&[0xFF, 0xFE, b'h', 0, b'i', 0]), "hi");
        assert_eq!(decode_text("中文".as_bytes()), "中文");
    }
}
