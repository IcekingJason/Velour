//! The controls. A view is a function that draws itself and says what can be clicked;
//! anything that has to move is declared here and carried out by the compositor.
use crate::state::*;
use smooth_compose::reading::starts_rtl;
use smooth_compose::{Align, Bitmap, Painter, TextStyle};
use smooth_core::color::{Color, Palette};
use smooth_core::{rect, Rect};
use std::rc::Rc;

pub mod g {
    //! Glyphs of Segoe Fluent Icons.
    pub const SETTINGS: char = '\u{E713}';
    pub const SEARCH: char = '\u{E721}';
    pub const REFRESH: char = '\u{E72C}';
    pub const WIFI: [char; 5] = ['\u{EB5E}', '\u{E872}', '\u{E873}', '\u{E874}', '\u{E701}'];
    pub const ETHERNET: char = '\u{E839}';
    pub const OFFLINE: char = '\u{F384}';
    pub const BLUETOOTH: char = '\u{E702}';
    pub const VOLUME: [char; 4] = ['\u{E992}', '\u{E993}', '\u{E994}', '\u{E995}'];
    pub const MUTE: char = '\u{E74F}';
    pub const POWER: char = '\u{E7E8}';
    pub const LOCK: char = '\u{E72E}';
    pub const MOON: char = '\u{E708}';
    pub const HIBERNATE: char = '\u{E917}';
    pub const RESTART: char = '\u{E777}';
    pub const SIGN_OUT: char = '\u{F3B1}';
    pub const PLAY: char = '\u{F5B0}';
    pub const PAUSE: char = '\u{F8AE}';
    pub const NEXT: char = '\u{F8AD}';
    pub const PREV: char = '\u{F8AC}';
    pub const BELL: char = '\u{EA8F}';
    pub const CALENDAR: char = '\u{E787}';
    pub const ADD: char = '\u{E710}';
    pub const DOWNLOAD: char = '\u{E896}';
    pub const DELETE: char = '\u{E74D}';
    pub const PIN: char = '\u{E718}';
    pub const UNPIN: char = '\u{E77A}';
    pub const CLOSE: char = '\u{E711}';
    pub const CHECK: char = '\u{E73E}';
    pub const RIGHT: char = '\u{E76C}';
    pub const LEFT: char = '\u{E76B}';
    pub const DOWN: char = '\u{E70D}';
    pub const UP: char = '\u{E70E}';
    pub const BACK: char = '\u{E72B}';
    pub const FOLDER: char = '\u{E8B7}';
    /// Fluent's filled folder (FolderFill).
    pub const FOLDER_FILL: char = '\u{E8D5}';
    pub const FILE: char = '\u{E8A5}';
    pub const GLOBE: char = '\u{E774}';
    pub const CALC: char = '\u{E8EF}';
    pub const COPY: char = '\u{E8C8}';
    pub const PASTE: char = '\u{E77F}';
    pub const CAMERA: char = '\u{E722}';
    pub const MIC: char = '\u{E720}';
    pub const MIC_OFF: char = '\u{EC54}';
    pub const SUN: char = '\u{E706}';
    pub const NIGHT: char = '\u{F08C}';
    pub const TIMER: char = '\u{E916}';
    pub const CLOCK: char = '\u{E823}';
    pub const CPU: char = '\u{E950}';
    pub const MEMORY: char = '\u{EEA0}';
    pub const DISK: char = '\u{EDA2}';
    pub const USB: char = '\u{E88E}';
    pub const NETWORK: char = '\u{E968}';
    pub const HOTSPOT: char = '\u{E88A}';
    pub const VPN: char = '\u{E705}';
    pub const AIRPLANE: char = '\u{E709}';
    pub const CONTRAST: char = '\u{E793}';
    pub const SLIDERS: char = '\u{E9E9}';
    pub const HEADPHONES: char = '\u{E7F6}';
    pub const SPEAKER: char = '\u{E7F5}';
    pub const KEYBOARD: char = '\u{E765}';
    pub const MOUSE: char = '\u{E962}';
    pub const GAMEPAD: char = '\u{E7FC}';
    pub const PHONE: char = '\u{E8EA}';
    pub const PERSON: char = '\u{E77B}';
    pub const BRUSH: char = '\u{E771}';
    pub const APPS: char = '\u{E71D}';
    pub const TASK_VIEW: char = '\u{E7C4}';
    pub const BAR: char = '\u{E90E}';
    pub const ISLANDS: char = '\u{F246}';
    pub const INFO: char = '\u{E946}';
    pub const LINK: char = '\u{E71B}';
    pub const SHIELD: char = '\u{EA18}';
    pub const PICTURE: char = '\u{E8B9}';
    pub const TEXT: char = '\u{E8D2}';
    pub const MORE: char = '\u{E712}';
    pub const LEAF: char = '\u{EC0A}';
    pub const SPEED: char = '\u{EC4A}';
    pub const CODE: char = '\u{E943}';
    pub const HOME: char = '\u{E80F}';
    pub const SEE: char = '\u{E7B3}';
    pub const HIDE: char = '\u{ED1A}';
    pub const WINDOW: char = '\u{E8A7}';
    pub const FOCUS: char = '\u{F272}';
    pub const TODO: char = '\u{E9D5}';
    pub const STASH: char = '\u{F0E3}';
    pub const BOLT: char = '\u{E945}';
    pub const SCREEN: char = '\u{E7F4}';
    pub const PLACE: char = '\u{E707}';
    pub const CAST: char = '\u{EC15}';
    pub const PICKER: char = '\u{EF3C}';
    pub const ACCESS: char = '\u{E776}';
    pub const EDIT: char = '\u{E70F}';
    pub const QR: char = '\u{ED14}';
    pub const KEY: char = '\u{E8D7}';
    pub const STOP: char = '\u{E71A}';
    pub const BATTERY: [char; 11] = ['\u{E850}', '\u{E851}', '\u{E852}', '\u{E853}', '\u{E854}', '\u{E855}', '\u{E856}', '\u{E857}', '\u{E858}', '\u{E859}', '\u{E83F}'];
    pub const SAVER: [char; 11] = ['\u{E863}', '\u{E864}', '\u{E865}', '\u{E866}', '\u{E867}', '\u{E868}', '\u{E869}', '\u{E86A}', '\u{E86B}', '\u{EA94}', '\u{EA95}'];
    pub const CHARGING: [char; 11] = ['\u{E85A}', '\u{E85B}', '\u{E85C}', '\u{E85D}', '\u{E85E}', '\u{E85F}', '\u{E860}', '\u{E861}', '\u{E862}', '\u{E83E}', '\u{EA93}'];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Art {
    Home,
    /// The Quick settings / control centre glyph; kept ready for its own surfaces.
    #[allow(dead_code)]
    Options,
    Clipboard,
    Todo,
    Bell,
    Pin,
    Apps,
    /// Draws paths
    #[allow(dead_code)]
    Keyboard,
    Calendar,
    Bot,
    Speaker,
    Brightness,
    Info,
    Lock,
    Number,
    Key,
}

/// Draws one of the two-tone icons whose shapes are taken from the official Fluent UI System Icons 24 px assets,
/// recoloured with `primary` and `secondary`.
pub fn draw_art(p: &Painter, r: Rect, art: Art, primary: Color, secondary: Color) {
    const HOME_DOOR: &str = "M9 13H15V21H9V13Z";
    const HOME_BODY: &str = "M13.4508 4.53318C12.6128 3.82618 11.3872 3.82618 10.5492 4.53318L3.79916 10.2277C3.29241 10.6552 3 11.2845 3 11.9475V19.2526C3 20.2191 3.7835 21.0026 4.75 21.0026H7.75H9.5V15.25C9.5 14.5707 10.0418 14.018 10.7169 14.0004H13.2831C13.9582 14.018 14.5 14.5707 14.5 15.25V21.0026H16.25H19.25C20.2165 21.0026 21 20.2191 21 19.2526V11.9475C21 11.2845 20.7076 10.6552 20.2008 10.2277L13.4508 4.53318Z";
    const HOME_ROOF_A: &str = "M12.8044 2.2988C12.3455 1.9004 11.6545 1.9004 11.1956 2.2988L2.40744 9.92806C1.90688 10.3626 1.86123 11.1118 2.30548 11.6014C2.74973 12.0911 3.51565 12.1357 4.01621 11.7012L12 4.77023L19.9838 11.7012C20.4844 12.1357 21.2503 12.0911 21.6945 11.6014C22.1388 11.1118 22.0931 10.3626 21.5926 9.92806L12.8044 2.2988Z";
    const HOME_ROOF_B: &str = "M11.1956 2.2988C11.6545 1.9004 12.3455 1.9004 12.8044 2.2988L21.5926 9.92806C22.0931 10.3626 22.1388 11.1118 21.6945 11.6014C21.2503 12.0911 20.4844 12.1357 19.9838 11.7012L12 4.77023L4.01621 11.7012C3.51565 12.1357 2.74973 12.0911 2.30548 11.6014C1.86123 11.1118 1.90688 10.3626 2.40744 9.92806L11.1956 2.2988Z";
    const OPTIONS_TOP: &str =
        "M22 7.25C22 6.83579 21.6642 6.5 21.25 6.5H2.75L2.64823 6.50685C2.28215 6.55651 2 6.8703 2 7.25C2 7.66421 2.33579 8 2.75 8H21.25L21.3518 7.99315C21.7178 7.94349 22 7.6297 22 7.25Z";
    const OPTIONS_BOTTOM: &str =
        "M22 16.75C22 16.3358 21.6642 16 21.25 16H2.75L2.64823 16.0068C2.28215 16.0565 2 16.3703 2 16.75C2 17.1642 2.33579 17.5 2.75 17.5H21.25L21.3518 17.4932C21.7178 17.4435 22 17.1297 22 16.75Z";
    const OPTIONS_TOP_KNOB: &str = "M18.5 7.25C18.5 9.04493 17.0449 10.5 15.25 10.5C13.4551 10.5 12 9.04493 12 7.25C12 5.45507 13.4551 4 15.25 4C17.0449 4 18.5 5.45507 18.5 7.25Z";
    const OPTIONS_BOTTOM_KNOB: &str = "M12 16.75C12 18.5449 10.545 20 8.75004 20C6.95512 20 5.50004 18.5449 5.50004 16.75C5.50004 14.9551 6.95512 13.5 8.75004 13.5C10.545 13.5 12 14.9551 12 16.75Z";
    const CLIPBOARD_BOARD: &str = "M4 6.25C4 5.00736 5.00736 4 6.25 4H17.75C18.9926 4 20 5.00736 20 6.25V19.75C20 20.9926 18.9926 22 17.75 22H6.25C5.00736 22 4 20.9926 4 19.75V6.25Z";
    const CLIPBOARD_CLIP: &str = "M8 4.25C8 5.49264 9.00736 6.5 10.25 6.5H13.75C14.9926 6.5 16 5.49264 16 4.25C16 3.00736 14.9926 2 13.75 2H10.25C9.00736 2 8 3.00736 8 4.25Z";
    const TODO_BOARD: &str = "M3 6.25C3 4.45507 4.45507 3 6.25 3H17.75C19.5449 3 21 4.45507 21 6.25V17.75C21 19.5449 19.5449 21 17.75 21H6.25C4.45507 21 3 19.5449 3 17.75V6.25Z";
    const TODO_MARKS: &str = "M12.5 9.25C12.5 9.66421 12.8358 10 13.25 10H16.75C17.1642 10 17.5 9.66421 17.5 9.25C17.5 8.83579 17.1642 8.5 16.75 8.5H13.25C12.8358 8.5 12.5 8.83579 12.5 9.25ZM13.2501 14C12.8358 14 12.5001 14.3358 12.5001 14.75C12.5001 15.1642 12.8358 15.5 13.2501 15.5H16.7499C17.1642 15.5 17.4999 15.1642 17.4999 14.75C17.4999 14.3358 17.1642 14 16.7499 14H13.2501ZM10.7803 8.78033C11.0732 8.48744 11.0732 8.01256 10.7803 7.71967C10.4874 7.42678 10.0126 7.42678 9.71967 7.71967L8.25 9.18934L7.78033 8.71967C7.48744 8.42678 7.01256 8.42678 6.71967 8.71967C6.42678 9.01256 6.42678 9.48744 6.71967 9.78033L7.71967 10.7803C8.01256 11.0732 8.48744 11.0732 8.78033 10.7803L10.7803 8.78033ZM10.7803 13.2197C10.4874 12.9268 10.0126 12.9268 9.71967 13.2197L8.25 14.6893L7.78033 14.2197C7.48744 13.9268 7.01256 13.9268 6.71967 14.2197C6.42678 14.5126 6.42678 14.9874 6.71967 15.2803L7.71967 16.2803C8.01256 16.5732 8.48744 16.5732 8.78033 16.2803L10.7803 14.2803C11.0732 13.9874 11.0732 13.5126 10.7803 13.2197Z";
    const BELL_BODY: &str = "M12 2.00391C16.1421 2.00391 19.5 5.36177 19.5 9.50391V13.5024L20.9183 16.6625C20.9732 16.7848 21.0016 16.9174 21.0016 17.0515C21.0016 17.5762 20.5763 18.0015 20.0516 18.0015H3.95219C3.8184 18.0015 3.68613 17.9733 3.56402 17.9186C3.08515 17.7042 2.87073 17.1422 3.08511 16.6633L4.50001 13.5028L4.50011 9.49099L4.50453 9.24107C4.6436 5.21035 7.95588 2.00391 12 2.00391Z";
    const BELL_CLAPPER: &str = "M15 18C15 19.6569 13.6569 21 12 21C10.3431 21 9 19.6569 9 18C9 16.3431 10.3431 15 12 15C13.6569 15 15 16.3431 15 18Z";
    const PIN_NEEDLE: &str = "M9.53033 15.5304L4.28033 20.7804C3.98744 21.0733 3.51256 21.0733 3.21967 20.7804C2.92678 20.4875 2.92678 20.0126 3.21967 19.7197L8.46967 14.4697L9.53033 15.5304Z";
    const PIN_BODY: &str = "M21.0682 7.75765L16.2425 2.93189C14.9152 1.60462 12.6777 1.96772 11.8382 3.6466L9.40283 8.51748C9.31514 8.69287 9.16224 8.82694 8.9769 8.89096L4.81062 10.3302C3.93793 10.6317 3.68202 11.7427 4.33489 12.3956L11.6046 19.6653C12.2574 20.3181 13.3684 20.0622 13.6699 19.1895L15.1092 15.0232C15.1732 14.8379 15.3073 14.685 15.4827 14.5973L20.3535 12.1619C22.0324 11.3224 22.3955 9.08491 21.0682 7.75765Z";
    const APPS_TOP_LEFT: &str = "M3 5.25C3 4.00736 4.00736 3 5.25 3H10.25C11.4926 3 12.5 4.00736 12.5 5.25V11C12.5 11.5523 12.0523 12 11.5 12H4C3.44772 12 3 11.5523 3 11V5.25Z";
    const APPS_BOTTOM_RIGHT: &str =
        "M18.75 11.5C19.9926 11.5 21 12.5074 21 13.75V18.75C21 19.9926 19.9926 21 18.75 21H13C12.4477 21 12 20.5523 12 20L12 12.5C12 11.9477 12.4477 11.5 13 11.5L18.75 11.5Z";
    const APPS_BOTTOM_LEFT: &str =
        "M12.5 20C12.5 20.5523 12.0523 21 11.5 21L5.25 21C4.00736 21 3 19.9926 3 18.75L3 12.5C3 11.9477 3.44772 11.5 4 11.5L11.5 11.5C12.0523 11.5 12.5 11.9477 12.5 12.5L12.5 20Z";
    const APPS_TOP_RIGHT: &str = "M15.4103 2.15901C16.2889 1.28033 17.7136 1.28033 18.5922 2.15901L21.8435 5.41027C22.7222 6.28895 22.7222 7.71357 21.8435 8.59225L18.5922 11.8435C17.7136 12.7222 16.2889 12.7222 15.4103 11.8435L12.159 8.59225C11.2803 7.71357 11.2803 6.28895 12.159 5.41027L15.4103 2.15901Z";
    const KEYBOARD_BODY: &str =
        "M19.7454 5C20.988 5 21.9954 6.00736 21.9954 7.25V16.7546C21.9954 17.9972 20.988 19.0046 19.7454 19.0046H4.25C3.00736 19.0046 2 17.9972 2 16.7546V7.25C2 6.00736 3.00736 5 4.25 5H19.7454Z";
    const CALENDAR_BODY: &str = "M21 8.5V17.75C21 19.5449 19.5449 21 17.75 21H6.25C4.45507 21 3 19.5449 3 17.75V8.5H21Z";
    const CALENDAR_MARKS: &str = "M7.25 15C6.55964 15 6 15.5596 6 16.25C6 16.9404 6.55964 17.5 7.25 17.5C7.94036 17.5 8.5 16.9404 8.5 16.25C8.5 15.5596 7.94036 15 7.25 15ZM12 15C11.3096 15 10.75 15.5596 10.75 16.25C10.75 16.9404 11.3096 17.5 12 17.5C12.6904 17.5 13.25 16.9404 13.25 16.25C13.25 15.5596 12.6904 15 12 15ZM7.25 10.5C6.55964 10.5 6 11.0596 6 11.75C6 12.4404 6.55964 13 7.25 13C7.94036 13 8.5 12.4404 8.5 11.75C8.5 11.0596 7.94036 10.5 7.25 10.5ZM12 10.5C11.3096 10.5 10.75 11.0596 10.75 11.75C10.75 12.4404 11.3096 13 12 13C12.6904 13 13.25 12.4404 13.25 11.75C13.25 11.0596 12.6904 10.5 12 10.5ZM16.75 10.5C16.0596 10.5 15.5 11.0596 15.5 11.75C15.5 12.4404 16.0596 13 16.75 13C17.4404 13 18 12.4404 18 11.75C18 11.0596 17.4404 10.5 16.75 10.5ZM17.75 3C19.5449 3 21 4.45507 21 6.25V7H3V6.25C3 4.45507 4.45507 3 6.25 3H17.75Z";
    const BOT_BODY: &str = "M18.3645 10.2834C18.4105 10.3159 18.4546 10.3508 18.4965 10.3879C18.4991 10.3438 18.5004 10.2994 18.5004 10.2546V5.74999C18.5004 4.50735 17.493 3.49999 16.2504 3.49999L12.7499 3.49949L12.7507 2.75049L12.7438 2.64872C12.6942 2.28264 12.3804 2.00049 12.0007 2.00049L11.8989 2.00733C11.5328 2.057 11.2507 2.37079 11.2507 2.75049L11.2499 3.49949L7.75036 3.49999C6.50772 3.49999 5.50036 4.50735 5.50036 5.74999V10.2546C5.50036 11.4972 6.50772 12.5046 7.75036 12.5046H15.5345C15.5411 12.4873 15.5474 12.4699 15.5534 12.4524L15.5622 12.426L16.0125 11.0417L16.0166 11.03C16.123 10.7286 16.3203 10.4678 16.5811 10.2834C16.8419 10.099 17.1535 10 17.4728 10C17.7921 10 18.1037 10.099 18.3645 10.2834ZM9.74965 6.49999C10.4396 6.49999 10.9989 7.05932 10.9989 7.74928C10.9989 8.43925 10.4396 8.99857 9.74965 8.99857C9.05969 8.99857 8.50036 8.43925 8.50036 7.74928C8.50036 7.05932 9.05969 6.49999 9.74965 6.49999ZM14.2424 6.49999C14.9324 6.49999 15.4917 7.05932 15.4917 7.74928C15.4917 8.43925 14.9324 8.99857 14.2424 8.99857C13.5524 8.99857 12.9931 8.43925 12.9931 7.74928C12.9931 7.05932 13.5524 6.49999 14.2424 6.49999ZM13.0428 14.0365L13.1554 13.9999H6.25391C5.01127 13.9999 4.00391 15.0073 4.00391 16.2499V17.1572C4.00391 18.25 4.48056 19.2884 5.30918 20.0008C6.87205 21.3445 9.11087 22.0011 12.0004 22.0011C14.0763 22.0011 15.8171 21.6621 17.2132 20.9731C16.9968 20.9321 16.7904 20.8451 16.6087 20.7166C16.3478 20.5322 16.1506 20.2714 16.0442 19.97L16.04 19.9583L15.5896 18.5733L15.5891 18.5717C15.5236 18.3736 15.4249 18.1886 15.2978 18.0243C15.251 17.9638 15.2003 17.9062 15.146 17.8517L14.7872 17.59L14.4284 17.4066L13.0428 16.9567L13.0311 16.9525C12.7299 16.8463 12.4689 16.6493 12.2842 16.3886C12.0996 16.1278 12.0004 15.8162 12.0004 15.4966C12.0004 15.1769 12.0996 14.8653 12.2843 14.6045C12.4689 14.3438 12.7299 14.1468 13.0311 14.0406L13.0428 14.0365Z";
    const BOT_SPARKLES: &str = "M15.8542 17.1457C15.9381 17.2298 16.0163 17.3189 16.0886 17.4123C16.2855 17.6666 16.4382 17.9533 16.5394 18.2604L16.9871 19.6371C17.0246 19.7432 17.0941 19.8351 17.186 19.9001C17.2779 19.9651 17.3878 20 17.5004 20C17.613 20 17.7228 19.9651 17.8147 19.9001C17.8967 19.8421 17.9609 19.7627 18.0004 19.6709C18.0051 19.6598 18.0096 19.6486 18.0136 19.6371L18.4614 18.2604C18.6006 17.8418 18.8356 17.4615 19.1478 17.1496C19.4599 16.8377 19.8405 16.6029 20.2594 16.4637L21.6372 16.0163C21.7434 15.9788 21.8353 15.9094 21.9004 15.8176C21.9654 15.7257 22.0004 15.616 22.0004 15.5034C22.0004 15.3909 21.9654 15.2812 21.9004 15.1893C21.8353 15.0975 21.7434 15.028 21.6372 14.9906L21.6096 14.9837L20.2318 14.5363C19.813 14.3971 19.4323 14.1623 19.1202 13.8504C18.8081 13.5385 18.5731 13.1582 18.4338 12.7396L17.986 11.3629C17.9486 11.2568 17.8791 11.1649 17.7872 11.0999C17.6953 11.0349 17.5854 11 17.4728 11C17.3602 11 17.2504 11.0349 17.1584 11.0999C17.0665 11.1649 16.997 11.2568 16.9596 11.3629L16.5118 12.7396L16.5004 12.7737C16.3626 13.1759 16.1361 13.5422 15.8374 13.8454C15.5302 14.1571 15.1551 14.3935 14.7413 14.5363L13.3635 14.9837C13.2573 15.0212 13.1654 15.0906 13.1003 15.1824C13.0353 15.2743 13.0004 15.384 13.0004 15.4966C13.0004 15.6091 13.0353 15.7188 13.1003 15.8107C13.1654 15.9025 13.2573 15.972 13.3635 16.0094L14.7413 16.4568C15.161 16.5967 15.5421 16.8326 15.8542 17.1457ZM23.0179 20.9646L23.7833 21.2132L23.7986 21.217C23.8576 21.2378 23.9087 21.2764 23.9448 21.3274C23.981 21.3784 24.0004 21.4394 24.0004 21.5019C24.0004 21.5644 23.981 21.6254 23.9448 21.6764C23.9087 21.7275 23.8576 21.766 23.7986 21.7868L23.0332 22.0354C22.8005 22.1127 22.589 22.2432 22.4156 22.4164C22.2422 22.5897 22.1116 22.801 22.0343 23.0335L21.7855 23.7984C21.7647 23.8573 21.7261 23.9084 21.675 23.9445C21.6239 23.9806 21.5629 24 21.5004 24C21.4378 24 21.3768 23.9806 21.3257 23.9445C21.2747 23.9084 21.2361 23.8573 21.2152 23.7984L20.9665 23.0335C20.8896 22.8003 20.7593 22.5882 20.5858 22.4143C20.4124 22.2403 20.2007 22.1093 19.9676 22.0316L19.2021 21.783C19.1431 21.7622 19.092 21.7236 19.0559 21.6726C19.0198 21.6216 19.0004 21.5606 19.0004 21.4981C19.0004 21.4356 19.0198 21.3746 19.0559 21.3236C19.092 21.2725 19.1431 21.234 19.2021 21.2132L19.9676 20.9646C20.1974 20.8853 20.4058 20.7539 20.5765 20.5808C20.7471 20.4076 20.8753 20.1974 20.9512 19.9665L21.1999 19.2016C21.2207 19.1427 21.2593 19.0916 21.3104 19.0555C21.3615 19.0194 21.4225 19 21.4851 19C21.5476 19 21.6086 19.0194 21.6597 19.0555C21.7108 19.0916 21.7494 19.1427 21.7702 19.2016L22.019 19.9665C22.0963 20.199 22.2269 20.4103 22.4003 20.5836C22.5737 20.7568 22.7851 20.8873 23.0179 20.9646Z";
    const SPEAKER_BODY: &str = "M15 4.25049V19.7461C15 20.8247 13.7255 21.397 12.9194 20.6802L8.42793 16.6865C8.29063 16.5644 8.11329 16.497 7.92956 16.497H4.25C3.00736 16.497 2 15.4896 2 14.247V9.74907C2 8.50643 3.00736 7.49907 4.25 7.49907H7.92961C8.11333 7.49907 8.29065 7.43165 8.42794 7.30958L12.9195 3.31631C13.7255 2.59964 15 3.17187 15 4.25049Z";
    const SPEAKER_WAVES: &str = "M18.9916 5.89782C19.3244 5.65128 19.7941 5.72126 20.0407 6.05411C21.2717 7.71619 22 9.77439 22 12.0005C22 14.2266 21.2717 16.2848 20.0407 17.9469C19.7941 18.2798 19.3244 18.3497 18.9916 18.1032C18.6587 17.8567 18.5888 17.387 18.8353 17.0541C19.8815 15.6416 20.5 13.8943 20.5 12.0005C20.5 10.1067 19.8815 8.35945 18.8353 6.9469C18.5888 6.61404 18.6587 6.14435 18.9916 5.89782ZM17.143 8.36982C17.5072 8.17262 17.9624 8.30806 18.1596 8.67233C18.6958 9.66294 19 10.7973 19 12.0005C19 13.2037 18.6958 14.338 18.1596 15.3287C17.9624 15.6929 17.5072 15.8284 17.143 15.6312C16.7787 15.434 16.6432 14.9788 16.8404 14.6146C17.2609 13.8378 17.5 12.9482 17.5 12.0005C17.5 11.0528 17.2609 10.1632 16.8404 9.38642C16.6432 9.02216 16.7787 8.56701 17.143 8.36982Z";
    const SUN_CORE: &str =
        "M17 12C17 14.7614 14.7614 17 12 17C9.23858 17 7 14.7614 7 12C7 9.23858 9.23858 7 12 7C14.7614 7 17 9.23858 17 12ZM15.5 12C15.5 10.067 13.933 8.5 12 8.5V15.5C13.933 15.5 15.5 13.933 15.5 12Z";
    const SUN_RAYS: &str = "M12.75 2.75C12.75 2.33579 12.4142 2 12 2C11.5858 2 11.25 2.33579 11.25 2.75V4.25C11.25 4.66421 11.5858 5 12 5C12.4142 5 12.75 4.66421 12.75 4.25V2.75ZM22 12C22 12.4142 21.6642 12.75 21.25 12.75H19.75C19.3358 12.75 19 12.4142 19 12C19 11.5858 19.3358 11.25 19.75 11.25H21.25C21.6642 11.25 22 11.5858 22 12ZM12.75 19.75C12.75 19.3358 12.4142 19 12 19C11.5858 19 11.25 19.3358 11.25 19.75V21.25C11.25 21.6642 11.5858 22 12 22C12.4142 22 12.75 21.6642 12.75 21.25V19.75ZM5 12C5 12.4142 4.66421 12.75 4.25 12.75H2.75C2.33579 12.75 2 12.4142 2 12C2 11.5858 2.33579 11.25 2.75 11.25H4.25C4.66421 11.25 5 11.5858 5 12ZM5.28033 4.22004C4.98744 3.92714 4.51256 3.92714 4.21967 4.22004C3.92678 4.51293 3.92678 4.9878 4.21967 5.2807L5.71967 6.7807C6.01256 7.07359 6.48744 7.07359 6.78033 6.7807C7.07322 6.4878 7.07322 6.01293 6.78033 5.72004L5.28033 4.22004ZM4.21967 19.7807C4.51256 20.0736 4.98744 20.0736 5.28033 19.7807L6.78033 18.2807C7.07322 17.9878 7.07322 17.5129 6.78033 17.22C6.48744 16.9271 6.01256 16.9271 5.71967 17.22L4.21967 18.72C3.92678 19.0129 3.92678 19.4878 4.21967 19.7807ZM18.7197 4.22004C19.0126 3.92714 19.4874 3.92714 19.7803 4.22004C20.0732 4.51293 20.0732 4.9878 19.7803 5.2807L18.2803 6.7807C17.9874 7.07359 17.5126 7.07359 17.2197 6.7807C16.9268 6.4878 16.9268 6.01293 17.2197 5.72004L18.7197 4.22004ZM19.7803 19.7807C19.4874 20.0736 19.0126 20.0736 18.7197 19.7807L17.2197 18.2807C16.9268 17.9878 16.9268 17.5129 17.2197 17.22C17.5126 16.9271 17.9874 16.9271 18.2803 17.22L19.7803 18.72C20.0732 19.0129 20.0732 19.4878 19.7803 19.7807Z";
    const INFO_DISC: &str = "M12.0016 1.99902C17.5253 1.99902 22.0031 6.47687 22.0031 12.0006C22.0031 17.5243 17.5253 22.0021 12.0016 22.0021C6.47785 22.0021 2 17.5243 2 12.0006C2 6.47687 6.47785 1.99902 12.0016 1.99902Z";
    const INFO_MARK: &str = "M12 10.5C11.5858 10.5 11.25 10.8358 11.25 11.25V16.25C11.25 16.6642 11.5858 17 12 17C12.4142 17 12.75 16.6642 12.75 16.25V11.25C12.75 10.8358 12.4142 10.5 12 10.5ZM12 9C12.5523 9 13 8.55228 13 8C13 7.44772 12.5523 7 12 7C11.4477 7 11 7.44772 11 8C11 8.55228 11.4477 9 12 9Z";
    const LOCK_BODY: &str = "M12 1C14.7614 1 17 3.23858 17 6V8.00977C18.6781 8.13743 20 9.5392 20 11.25V18.75C20 20.5449 18.5449 22 16.75 22H7.25C5.45507 22 4 20.5449 4 18.75V11.25C4 9.5392 5.3219 8.13743 7 8.00977V6C7 3.23858 9.23858 1 12 1ZM12 2.5C10.067 2.5 8.5 4.067 8.5 6V8H15.5V6C15.5 4.067 13.933 2.5 12 2.5Z";
    const LOCK_KEYHOLE: &str = "M12 13.75C11.3096 13.75 10.75 14.3096 10.75 15C10.75 15.6904 11.3096 16.25 12 16.25C12.6904 16.25 13.25 15.6904 13.25 15C13.25 14.3096 12.6904 13.75 12 13.75Z";
    const NUMBER_GLYPH: &str = "M10.9848 3.16464C11.0756 2.61988 10.7076 2.10462 10.1629 2.01378C9.6181 1.92293 9.10284 2.29091 9.012 2.83567L8.15118 7.99772L3.99937 8.00016C3.44708 8.00049 2.99963 8.44847 2.99996 9.00075C3.00028 9.55304 3.44826 10.0005 4.00055 10.0002L7.81763 9.99791L7.15053 13.9983L2.99955 14.0002C2.44727 14.0004 1.99975 14.4483 2 15.0006C2.00025 15.5529 2.44816 16.0004 3.00045 16.0002L6.81699 15.9985L6.01034 20.8357C5.91949 21.3804 6.28747 21.8957 6.83223 21.9865C7.37699 22.0774 7.89225 21.7094 7.9831 21.1646L8.84475 15.9976L13.8203 15.9953L13.0136 20.8358C12.9228 21.3805 13.2908 21.8958 13.8356 21.9865C14.3803 22.0773 14.8956 21.7093 14.9863 21.1646L15.848 15.9944L20.0004 15.9926C20.5527 15.9923 21.0002 15.5444 21 14.9921C20.9998 14.4399 20.5518 13.9923 19.9996 13.9926L16.1814 13.9943L16.8483 9.9926L21.0005 9.99015C21.5528 9.98983 22.0003 9.54185 22 8.98956C21.9996 8.43728 21.5517 7.98983 20.9994 7.99015L17.1817 7.9924L17.9863 3.16456C18.0771 2.61978 17.7091 2.10456 17.1644 2.01376C16.6196 1.92297 16.1044 2.29099 16.0136 2.83576L15.1539 7.99359L10.179 7.99652L10.9848 3.16464Z";
    const NUMBER_HOLE: &str = "M9.84545 9.99672L14.8206 9.99379L14.1537 13.9952L9.1783 13.9974L9.84545 9.99672Z";
    const KEY_BODY: &str = "M8.94922 8.5998C8.94922 4.98559 11.885 2.0498 15.4992 2.0498C19.0963 2.0498 22.0492 4.86866 22.0492 8.4998C22.0492 12.114 19.1134 15.0498 15.4992 15.0498C14.9689 15.0498 14.4451 14.9738 13.9484 14.846C13.9241 15.515 13.3741 16.0498 12.6992 16.0498H10.9492V17.7998C10.9492 18.4902 10.3896 19.0498 9.69922 19.0498H7.94922V20.2998C7.94922 21.2663 7.16572 22.0498 6.19922 22.0498H3.69922C2.73272 22.0498 1.94922 21.2663 1.94922 20.2998V18.1282C1.94922 17.3989 2.23895 16.6994 2.75467 16.1837L8.99046 9.94791C9.04493 9.89344 9.07749 9.80529 9.05969 9.70382C8.99939 9.36017 8.94922 8.98701 8.94922 8.5998Z";
    const KEY_HOLE: &str = "M18.2493 6.99982C18.2493 6.30946 17.6896 5.74982 16.9993 5.74982C16.3089 5.74982 15.7493 6.30946 15.7493 6.99982C15.7493 7.69017 16.3089 8.24982 16.9993 8.24982C17.6896 8.24982 18.2493 7.69017 18.2493 6.99982Z";
    match art {
        Art::Home => {
            p.path_fill(HOME_DOOR, r, secondary);
            p.path_fill(HOME_BODY, r, primary);
            p.path_fill(HOME_ROOF_A, r, secondary);
            p.path_fill(HOME_ROOF_B, r, secondary);
        }
        Art::Options => {
            p.path_fill(OPTIONS_TOP, r, secondary);
            p.path_fill(OPTIONS_BOTTOM, r, secondary);
            p.path_fill(OPTIONS_TOP_KNOB, r, primary);
            p.path_fill(OPTIONS_BOTTOM_KNOB, r, primary);
        }
        Art::Clipboard => {
            p.path_fill(CLIPBOARD_BOARD, r, primary);
            p.path_fill(CLIPBOARD_CLIP, r, secondary);
        }
        Art::Todo => {
            p.path_fill(TODO_BOARD, r, secondary);
            p.path_fill(TODO_MARKS, r, primary);
        }
        Art::Bell => {
            p.path_fill(BELL_CLAPPER, r, secondary);
            p.path_fill(BELL_BODY, r, primary);
        }
        Art::Pin => {
            p.path_fill(PIN_NEEDLE, r, secondary);
            p.path_fill(PIN_BODY, r, primary);
        }
        Art::Apps => {
            p.path_fill(APPS_TOP_LEFT, r, secondary);
            p.path_fill(APPS_BOTTOM_RIGHT, r, secondary);
            p.path_fill(APPS_BOTTOM_LEFT, r, secondary);
            p.path_fill(APPS_TOP_RIGHT, r, primary);
        }
        Art::Keyboard => {
            p.path_fill(KEYBOARD_BODY, r, primary);
            let s = r.w.min(r.h) / 24.0;
            let (ox, oy) = (r.x + (r.w - 24.0 * s) / 2.0, r.y + (r.h - 24.0 * s) / 2.0);
            for x in [6.0, 8.995, 11.995, 14.995, 17.995] {
                p.circle(ox + x * s, oy + 9.0 * s, s, secondary);
            }
            for x in [7.505, 10.505, 13.505, 16.5] {
                p.circle(ox + x * s, oy + 12.0 * s, s, secondary);
            }
            p.fill(rect(ox + 6.0 * s, oy + 14.5 * s, 12.0 * s, 1.5 * s), 0.75 * s, secondary);
        }
        Art::Calendar => {
            p.path_fill(CALENDAR_BODY, r, secondary);
            p.path_fill(CALENDAR_MARKS, r, primary);
        }
        Art::Bot => {
            p.path_fill(BOT_BODY, r, primary);
            p.path_fill(BOT_SPARKLES, r, secondary);
        }
        Art::Speaker => {
            p.path_fill(SPEAKER_BODY, r, primary);
            p.path_fill(SPEAKER_WAVES, r, secondary);
        }
        Art::Brightness => {
            p.path_fill(SUN_CORE, r, primary);
            p.path_fill(SUN_RAYS, r, secondary);
        }
        Art::Info => {
            p.path_fill(INFO_DISC, r, primary);
            p.path_fill(INFO_MARK, r, secondary);
        }
        Art::Lock => {
            p.path_fill(LOCK_BODY, r, primary);
            p.path_fill(LOCK_KEYHOLE, r, secondary);
        }
        Art::Number => {
            p.path_fill(NUMBER_GLYPH, r, primary);
            p.path_fill(NUMBER_HOLE, r, secondary);
        }
        Art::Key => {
            p.path_fill(KEY_BODY, r, primary);
            p.path_fill(KEY_HOLE, r, secondary);
        }
    }
}

const TIMER_DISC: &str = "M12 5C16.6944 5 20.5 8.80558 20.5 13.5C20.5 18.1944 16.6944 22 12 22C7.30558 22 3.5 18.1944 3.5 13.5C3.5 8.80558 7.30558 5 12 5Z";
const TIMER_HAND: &str = "M12 8C11.6203 8 11.3065 8.28215 11.2568 8.64823L11.25 8.75V13.25L11.2568 13.3518C11.3065 13.7178 11.6203 14 12 14C12.3797 14 12.6935 13.7178 12.7432 13.3518L12.75 13.25V8.75L12.7432 8.64823C12.6935 8.28215 12.3797 8 12 8Z";
const TIMER_TOP: &str = "M19.1704 5.1226L19.2517 5.18424L20.4008 6.18424C20.7132 6.45617 20.7461 6.9299 20.4742 7.24236C20.2249 7.52878 19.8061 7.58026 19.4973 7.3774L19.416 7.31576L18.267 6.31576C17.9545 6.04383 17.9217 5.5701 18.1936 5.25764C18.4428 4.97122 18.8617 4.91974 19.1704 5.1226ZM14.25 2.5C14.6642 2.5 15 2.83579 15 3.25C15 3.6297 14.7178 3.94349 14.3518 3.99315L14.25 4H9.75C9.33579 4 9 3.66421 9 3.25C9 2.8703 9.28215 2.55651 9.64823 2.50685L9.75 2.5H14.25Z";

/// The timer and stopwatch: the Fluent timer disc with a hollow hand that turns around the dial.
pub fn draw_timer(p: &Painter, r: Rect, disc: Color, top: Color, angle: f32) {
    p.path_fill_cutout(TIMER_DISC, TIMER_HAND, r, disc, (12.0, 13.5), angle, 2.0);
    p.path_fill(TIMER_TOP, r, top);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TabIcon {
    Start,
    Search,
    Art(Art),
}
#[derive(Clone)]
pub struct IconTab {
    pub icon: TabIcon,
    pub count: u32,
    pub on: bool,
    pub act: Act,
    /// English or already translated name, used for the tooltip and screen readers.
    pub label: String,
    /// The family tone of this tab's icon and count badge; the accent is the default.
    pub tint: Tint,
}

/// Height reserved at the bottom of Search and Home for the shared Start / Search / Home switcher, and the gap
/// above it. Start puts the same switcher in the middle of its existing footer.
pub const NAV_H: f32 = 40.0;
pub const NAV_GAP: f32 = 10.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Button,
    Toggle(bool),
    Radio(bool),
    Slider,
    /// Work that goes on by itself.
    Progress,
    Field,
}

#[derive(Clone)]
pub struct Spot {
    pub r: Rect,
    pub act: Act,
    /// Right click.
    pub alt: Act,
    /// For screen readers.
    pub label: String,
    /// What it shows at the moment, also for them; may change while the button is held.
    pub detail: String,
    pub role: Role,
    /// Corner radius of the hover highlight; `None`: no highlight.
    pub glow: Option<f32>,
    /// A slider's value.
    pub value: f32,
    /// Shown in a bubble while hovering.
    pub tip: Option<String>,
    /// Can be dragged along the bar.
    pub drag: Option<String>,
    /// Something of the stash that can be dragged into other programs.
    pub take: Option<u64>,
    /// The sprite that gives way when this is pressed.
    pub pic: Option<String>,
}

/// A picture that keeps its identity between redraws, so it can glide to its new place.
#[derive(Clone)]
pub struct Sprite {
    pub key: String,
    pub r: Rect,
    pub draw: Drawn,
    /// On its upper right corner.
    pub badge: Option<Badge>,
    /// Grows when the pointer comes near.
    pub magnify: bool,
}
/// What an app wants to say on its icon.
#[derive(Clone)]
pub enum Badge {
    /// Painted by the program.
    Picture(Rc<Bitmap>),
    /// To be painted by us; empty for a plain dot.
    Number(String),
}
impl PartialEq for Badge {
    fn eq(&self, o: &Self) -> bool {
        match (self, o) {
            (Badge::Picture(a), Badge::Picture(b)) => Rc::ptr_eq(a, b),
            (Badge::Number(a), Badge::Number(b)) => a == b,
            _ => false,
        }
    }
}
impl Badge {
    /// Where it goes on an icon: over the upper right corner and a little beyond, large enough to read a number, small
    /// enough to leave the icon recognisable.
    pub fn place(&self, icon: Rect) -> Rect {
        let n = (icon.w * 0.62).round();
        let (w, h) = match self {
            Badge::Number(t) if t.is_empty() => (n * 0.65, n * 0.65),
            Badge::Number(t) => (n * [1.0, 1.0, 1.25, 1.6][t.len().min(3)], n),
            Badge::Picture(_) => (n, n),
        };
        rect((icon.right() + icon.w * 0.2 - w).round(), (icon.y - icon.w * 0.16).round(), w.round(), h.round())
    }
    pub fn draw(&self, p: &Painter, r: Rect) {
        match self {
            Badge::Picture(b) => p.image_fit(b, r, 1.0),
            Badge::Number(t) => {
                p.fill(r, r.h / 2.0, BADGE);
                p.text(t, r, Ui::style(r.h * 0.68, 700, Color::WHITE, Align::Center));
            }
        }
    }
}
/// The red that programs use for theirs, dark enough for white letters.
const BADGE: Color = smooth_core::color::rgb(0xd92d3a);

#[derive(Clone)]
pub enum Drawn {
    Icon(Rc<Bitmap>, f32),
    Dot(Color),
    /// The mark of Start.
    Mark,
    /// The same as four plain squares.
    Squares,
    /// The magnifier of the Search button, in the same round, two-tone manner as the mark: lens in the accent, the
    /// handle in its darker companion tone.
    Search,
    /// The notification-area button: a filled list of three marks after the Fluent list glyph, in the same two tones.
    Tray,
    /// Show desktop: a filled monitor after the Fluent screen glyph, in the same two tones.
    Desk,
    /// The two-tone keyboard mark of the optional input button: a filled badge with `中` in its native mode, or an
    /// outlined one with `A` for plain letters.
    Input(bool),
    /// A two-tone Fluent icon drawn from paths (`Art::Apps` for an app without one, `Art::Keyboard` for touch input).
    Art(Art),
}
impl Drawn {
    /// Whether it is the sign of Start, which turns while that is open.
    pub fn turns(&self) -> bool {
        matches!(self, Drawn::Mark | Drawn::Squares)
    }
}
impl PartialEq for Drawn {
    fn eq(&self, o: &Self) -> bool {
        match (self, o) {
            (Drawn::Icon(a, x), Drawn::Icon(b, y)) => Rc::ptr_eq(a, b) && x == y,
            (Drawn::Dot(a), Drawn::Dot(b)) => a == b,
            (Drawn::Art(a), Drawn::Art(b)) => a == b,
            (Drawn::Input(a), Drawn::Input(b)) => a == b,
            (Drawn::Mark, Drawn::Mark) | (Drawn::Squares, Drawn::Squares) | (Drawn::Search, Drawn::Search) | (Drawn::Tray, Drawn::Tray) | (Drawn::Desk, Drawn::Desk) => true,
            _ => false,
        }
    }
}

/// Everything a view declares besides what it paints.
#[derive(Default, Clone)]
pub struct Out {
    pub spots: Vec<Spot>,
    /// Full cells, including the spaces between shortcuts and the end of the last row.
    pub pin_cells: Vec<Rect>,
    /// Where the scrolled part goes and how tall it is.
    pub body: Option<(Rect, f32)>,
    /// The same for the list of the day.
    pub day: Option<(Rect, f32)>,
    /// Where the wheel turns the leaves of the calendar.
    pub leaves: Option<Rect>,
    pub caret: Option<Rect>,
    /// The selection frame; it glides between places.
    pub ring: Option<(Rect, f32)>,
    pub sprites: Vec<Sprite>,
    pub wave: Option<(Rect, Color)>,
    pub thumbs: Vec<(isize, Rect)>,
    /// Text too long for its place: it scrolls by.
    pub marquee: Option<(Rect, String, TextStyle)>,
    /// A line that changes now and then, as the words of a song do: each gives way to the next.
    pub verse: Option<(Rect, String, TextStyle)>,
    /// What belongs in the middle of the scrolled part.
    pub centre: Option<Rect>,
    /// Text fields: where the text starts, how wide it is, its size.
    pub edits: Vec<(Field, Rect, f32)>,
}
impl Out {
    /// The same on a page of width `w` that is laid out from right to left.
    fn mirror(&mut self, w: f32) {
        let flip = |r: &mut Rect| *r = r.mirror(w);
        self.spots.iter_mut().for_each(|s| flip(&mut s.r));
        self.sprites.iter_mut().for_each(|s| flip(&mut s.r));
        self.thumbs.iter_mut().for_each(|t| flip(&mut t.1));
        self.edits.iter_mut().for_each(|e| flip(&mut e.1));
        self.pin_cells.iter_mut().chain(&mut self.leaves).chain(&mut self.caret).chain(&mut self.centre).for_each(flip);
        self.body.iter_mut().chain(&mut self.day).chain(&mut self.ring).for_each(|b| flip(&mut b.0));
        self.wave.iter_mut().for_each(|w| flip(&mut w.0));
        self.marquee.iter_mut().chain(&mut self.verse).for_each(|t| flip(&mut t.0));
    }
}

pub struct Ui<'a, 'p> {
    pub p: &'a mut Painter<'p>,
    pub st: &'a State,
    pub c: Palette,
    pub out: Out,
    pub ctx: Ctx,
}

/// What depends on the screen the view is on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ctx {
    /// How many app buttons fit in the bar.
    pub apps: usize,
    pub monitor: isize,
    pub w: f32,
    pub h: f32,
    /// The Windows touch keyboard, on this screen and in units of the interface, when it is showing.
    pub keyboard: Option<Rect>,
}
impl Ctx {
    /// The height of the part of the screen panels may use: the whole screen, or what is above the touch keyboard.
    pub fn room(&self) -> f32 {
        self.keyboard.map_or(self.h, |k| k.y.clamp(0.0, self.h))
    }
    /// A wanted panel height capped to what fits on the usable part of the screen, leaving `inset` for margins.
    pub fn fit(&self, want: f32, inset: f32) -> f32 {
        want.min((self.room() - inset).max(1.0))
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Primary,
    Normal,
    Quiet,
}

impl<'a, 'p> Ui<'a, 'p> {
    pub fn new(p: &'a mut Painter<'p>, st: &'a State, ctx: Ctx) -> Self {
        p.mirror(st.rtl);
        Ui { p, st, c: st.pal, out: Out::default(), ctx }
    }
    /// What the view declared, where it really is on the page. Until then all places count from the side where one begins to
    /// read; whoever paints afterwards means the real ones too.
    pub fn done(self) -> Out {
        let mut out = self.out;
        if self.p.mirrored() {
            out.mirror(self.p.size.0);
            self.p.mirror(false);
        }
        out
    }
    /// A place inside of `all` that is the same in every language: the digits of a code, the keys of a player.
    pub fn fixed(&self, r: Rect, all: Rect) -> Rect {
        if self.p.mirrored() {
            rect(all.x + all.right() - r.right(), r.y, r.w, r.h)
        } else {
            r
        }
    }
    pub fn style(size: f32, weight: u16, color: Color, align: Align) -> TextStyle {
        TextStyle { size, weight, align, color, wrap: false }
    }
    pub fn text(&self, s: &str, r: Rect, size: f32, weight: u16, color: Color) {
        self.p.text(s, r, Self::style(size, weight, color, Align::Left));
    }
    pub fn center(&self, s: &str, r: Rect, size: f32, weight: u16, color: Color) {
        self.p.text(s, r, Self::style(size, weight, color, Align::Center));
    }
    /// A label wrapped to at most the height of `r`, vertically centred there (one line in a two-line box sits in the
    /// middle, two lines fill it), so grid rows stay aligned.
    pub fn wrap_label(&self, s: &str, r: Rect, size: f32, weight: u16, color: Color) {
        if s.is_empty() || r.w <= 0.0 {
            return;
        }
        let h = self.p.shared().measure(s, size, weight, Some(r.w)).1.min(r.h);
        let y = r.y + ((r.h - h) / 2.0).max(0.0);
        self.p.text(s, rect(r.x, y, r.w, r.h), TextStyle { size, weight, align: Align::Center, color, wrap: true });
    }
    pub fn right(&self, s: &str, r: Rect, size: f32, weight: u16, color: Color) {
        self.p.text(s, r, Self::style(size, weight, color, Align::Right));
    }
    /// Wrapped text. Returns its height.
    pub fn para(&self, s: &str, r: Rect, size: f32, color: Color) -> f32 {
        let h = self.p.shared().measure(s, size, 400, Some(r.w)).1;
        self.p.text(s, rect(r.x, r.y, r.w, h.min(r.h) + 1.0), TextStyle { size, weight: 400, align: Align::Left, color, wrap: true });
        h
    }
    pub fn card(&self, r: Rect) {
        self.plate(r, 16.0, self.c.card);
    }
    /// A shape with a faint fill: a card, a field, a key.
    pub fn plate(&self, r: Rect, radius: f32, col: Color) {
        plate(self.p, &self.c, r, radius, col);
    }
    /// The same for the one that is on.
    pub fn chosen(&self, r: Rect, radius: f32, strength: f32) {
        match self.c.edge {
            Some(_) => self.p.stroke(r.inset(1.0, 1.0), radius - 1.0, 2.0, self.c.accent),
            None => self.p.fill(r, radius, self.c.accent.alpha(strength)),
        }
    }
    /// The same in the colour of a song, fading towards the end of the line.
    pub fn wash(&self, r: Rect, radius: f32, tint: Color, to: f32) {
        match self.c.edge {
            Some(_) => self.plate(r, radius, self.c.card),
            None => self.p.fill_gradient(r, radius, &[(0.0, tint.alpha(0.26)), (1.0, tint.alpha(to))], true),
        }
    }
    /// Make an area clickable.
    pub fn spot(&mut self, r: Rect, label: &str, glow: f32, act: Act) -> &mut Spot {
        self.out.spots.push(Spot {
            r,
            act,
            alt: Act::None,
            label: label.into(),
            detail: String::new(),
            role: Role::Button,
            glow: Some(glow),
            value: 0.0,
            tip: None,
            drag: None,
            take: None,
            pic: None,
        });
        self.out.spots.last_mut().unwrap()
    }
    pub fn icon_button(&mut self, r: Rect, glyph: char, label: &str, act: Act) -> &mut Spot {
        self.p.icon(glyph, r, 15.0, self.c.dim);
        let s = self.spot(r, label, r.h / 2.0, act);
        // Without words on it, it says them when pointed at.
        s.tip = Some(label.into());
        s
    }
    pub fn button(&mut self, r: Rect, glyph: Option<char>, label: &str, kind: Kind, act: Act) -> &mut Spot {
        let (bg, fg) = match kind {
            Kind::Primary => (self.c.accent, self.c.on_accent),
            Kind::Normal => (self.c.track, self.c.text),
            Kind::Quiet => (Color::BLACK.alpha(0.0), self.c.dim),
        };
        let q = (r.h / 2.0).min(14.0);
        if kind == Kind::Normal {
            self.plate(r, q, bg);
        } else {
            self.p.fill(r, q, bg);
        }
        match glyph {
            Some(gl) if label.is_empty() => self.p.icon(gl, r, 14.0, fg),
            Some(gl) => {
                let w = self.p.measure(label, 13.0, 600) + 22.0;
                let mut row = r.center(w.min(r.w - 12.0), r.h);
                self.p.icon(gl, row.cut_left(16.0), 14.0, fg);
                row.cut_left(6.0);
                self.text(label, row, 13.0, 600, fg);
            }
            None => self.center(label, r.inset(8.0, 0.0), 13.0, 600, fg),
        }
        self.spot(r, label, q, act)
    }
    /// The whole row is interactive. Padding positions only the switch itself.
    pub fn toggle(&mut self, r: Rect, pad: f32, radius: f32, on: bool, label: &str, act: Act) {
        self.draw_toggle(r, pad, on);
        self.spot(r, label, radius, act).role = Role::Toggle(on);
    }
    fn draw_toggle(&self, r: Rect, pad: f32, on: bool) {
        let t = rect(r.right() - pad - 42.0, r.cy() - 12.0, 42.0, 24.0);
        if on {
            self.p.fill(t, 12.0, self.c.accent);
        } else {
            self.plate(t, 12.0, self.c.track);
        }
        let x = if on { t.right() - 12.0 } else { t.x + 12.0 };
        self.p.circle(x, t.cy(), 8.5, if on { self.c.on_accent } else { self.c.dim });
    }
    /// A thick slider with an icon inside.
    pub fn slider(&mut self, r: Rect, value: f32, glyph: Option<char>, label: &str, slide: Slide) -> &mut Spot {
        let v = value.clamp(0.0, 1.0);
        let q = r.h / 2.0;
        self.plate(r, q, self.c.track);
        let fill = rect(r.x, r.y, (r.h + (r.w - r.h) * v).max(r.h), r.h);
        self.p.fill(fill, q, self.c.accent);
        if let Some(gl) = glyph {
            self.p.icon(gl, rect(r.x, r.y, r.h, r.h), (r.h * 0.44).min(17.0), self.c.on_accent);
        }
        let s = self.spot(r, label, q, Act::Slide(slide));
        s.role = Role::Slider;
        s.glow = None;
        s.value = v;
        s
    }
    pub fn segments(&mut self, r: Rect, items: &[(String, bool, Act)]) {
        self.plate(r, 12.0, self.c.well);
        let (back, ink) = if self.c.edge.is_some() { (self.c.accent, self.c.on_accent) } else { (self.c.raised, self.c.text) };
        // Equal parts, unless one of the texts needs more. Then the others give of what they have to spare.
        let mut left = r.inset(3.0, 3.0);
        let need: Vec<f32> = items.iter().map(|i| self.p.measure(&i.0, 12.5, 600) + 10.0).collect();
        let n = items.len() as f32;
        let even = (left.w - 3.0 * (n - 1.0)) / n;
        let spare = even - need.iter().sum::<f32>() / n;
        let fair = spare < 0.0 || need.iter().all(|w| *w <= even);
        for ((label, on, act), need) in items.iter().zip(need) {
            let cell = left.cut_left(if fair { even } else { need + spare });
            left.cut_left(3.0);
            if *on {
                self.p.fill(cell, 9.5, back);
            }
            self.center(label, cell.inset(4.0, 0.0), 12.5, if *on { 600 } else { 400 }, if *on { ink } else { self.c.dim });
            let s = self.spot(cell, label, 9.5, act.clone());
            s.role = Role::Radio(*on);
        }
    }
    /// A row of icon-only tabs in the same well as `segments`, for places where the icons are recognisable on their
    /// own. An optional count sits in a small badge beside the icon.
    pub fn icon_tabs(&mut self, r: Rect, items: &[IconTab]) {
        if items.is_empty() {
            return;
        }
        let c = self.c;
        self.p.fill(r, 12.0, c.well);
        let cells = r.inset(3.0, 3.0).columns(items.len(), 3.0);
        for (item, cell) in items.iter().zip(cells) {
            if item.on {
                self.p.fill(cell, 9.5, c.raised);
            }
            let tone = super::views::search::tint_color(&c, item.tint);
            let ink = smooth_core::color::ink_on(tone);
            let badge = (item.count > 0).then(|| if item.count > 99 { "99+".to_string() } else { item.count.to_string() });
            let badge_w = badge.as_ref().map_or(0.0, |t| (self.p.measure(t, 9.0, 600) + 8.0).max(15.0));
            let group_w = 22.0 + if badge.is_some() { 3.0 + badge_w } else { 0.0 };
            let left = cell.cx() - group_w / 2.0;
            let icon = rect(left, cell.cy() - 11.0, 22.0, 22.0);
            match item.icon {
                TabIcon::Start | TabIcon::Search => {
                    let pal = if item.on { Palette { accent: tone, ..c } } else { Palette { accent: c.dim, text: c.dim, ..c } };
                    let d = if item.icon == TabIcon::Start { Drawn::Mark } else { Drawn::Search };
                    draw_sprite(self.p, &pal, &d, icon.inset(1.0, 1.0));
                }
                TabIcon::Art(art) => {
                    let (primary, secondary) = if item.on { (tone, tone.mix(c.text, 0.55)) } else { (c.dim, c.faint) };
                    draw_art(self.p, icon, art, primary, secondary);
                }
            }
            if let Some(text) = badge {
                let b = rect(left + 25.0, cell.cy() - 7.5, badge_w, 15.0);
                self.p.fill(b, 7.5, tone);
                self.center(&text, b, 9.0, 600, ink);
            }
            let label = if item.count > 0 { format!("{} {}", item.label, item.count) } else { item.label.clone() };
            let s = self.spot(cell, &label, 9.5, item.act.clone());
            s.role = Role::Radio(item.on);
            s.tip = Some(label);
        }
    }
    /// The icon-only Start / Search / Home switcher at the bottom of those three panels, centred in `area`.
    pub fn nav_tabs(&mut self, area: Rect, active: &What) {
        let r = rect(area.cx() - 75.0, area.cy() - 18.0, 150.0, 36.0);
        let item = |icon, name: &'static str, what: What, tint: Tint| IconTab {
            icon,
            count: 0,
            on: active == &what,
            act: if active == &what { Act::None } else { Act::Open(what) },
            label: smooth_core::i18n::tr(name).into(),
            tint,
        };
        let items =
            [item(TabIcon::Start, "Start", What::Start, Tint::Accent), item(TabIcon::Search, "Search", What::Search, Tint::Cool), item(TabIcon::Art(Art::Home), "Home", What::Home, Tint::Mint)];
        self.icon_tabs(r, &items);
    }
    pub fn field(&mut self, r: Rect, f: Field, placeholder: &str, glyph: Option<char>, size: f32) {
        let on = self.st.field == Some(f);
        let q = (r.h / 2.0).min(14.0);
        self.plate(r, q, if on { self.c.raised } else { self.c.well });
        if on && self.c.edge.is_some() {
            self.chosen(r, q, 0.0);
        }
        let mut a = r.inset(14.0, 0.0);
        if let Some(gl) = glyph {
            self.p.icon(gl, a.cut_left(18.0), 15.0, self.c.dim);
            a.cut_left(8.0);
        }
        let s = self.spot(r, placeholder, 14.0, Act::Field(f));
        s.role = Role::Field;
        s.glow = None;
        // A plus adds what was typed, like Enter. An input method has to finish its word first.
        if glyph == Some(g::ADD) && self.st.drafts.get(&f).is_some_and(|t| !t.text.trim().is_empty() && !t.composing()) {
            let side = r.h - 8.0;
            self.spot(rect(r.x + 23.0, r.cy(), 0.0, 0.0).center(side, side), placeholder, side / 2.0, Act::Submit(f));
        }
        self.edit(a, f, placeholder, size);
    }
    /// The text of a field, its selection, inline IME composition and caret.
    pub fn edit(&mut self, mut a: Rect, f: Field, placeholder: &str, size: f32) {
        let empty = Default::default();
        let t = self.st.drafts.get(&f).unwrap_or(&empty);
        let on = self.st.field == Some(f);
        let secret = self.st.masked(f);
        let mask = |s: String| if secret { "•".repeat(s.chars().count()) } else { s };
        let shown = mask(if on { t.display_text() } else { t.text.clone() });
        // Keep the folder title centred during edits, including selection and IME text.
        let (sh, rtl) = (self.p.shared(), starts_rtl(&shown));
        let wide = sh.typed(&shown, size, 400, rtl);
        if f == Field::FolderName {
            let pad = ((a.w - if shown.is_empty() { self.p.measure(placeholder, size, 400) } else { wide }) / 2.0).max(0.0);
            a.cut_left(pad);
        }
        if shown.is_empty() {
            self.text(placeholder, a, size, 400, self.c.faint);
        }
        // From where the text begins in the field, which is its right edge in a mirrored layout.
        let mirrored = self.p.mirrored();
        let left = sh.caret_at(&shown, size, 400, if on { t.display_caret() } else { t.caret }, rtl);
        let caret = if mirrored { wide - left } else { left };
        let pieces = |range| {
            let all = sh.pieces(&shown, size, 400, range, rtl).into_iter();
            all.map(|(l, r)| if mirrored { (wide - r, wide - l) } else { (l, r) }).collect::<Vec<_>>()
        };
        let preedit = on.then(|| t.preedit_range()).flatten();
        let marked = if on && preedit.is_none() { pieces(t.selection()) } else { vec![] };
        // Keep the caret in view.
        let shift = (caret - a.w + 4.0).max(0.0);
        self.out.edits.push((f, rect(a.x - shift, a.y, a.w + shift, a.h), size));
        self.p.clip(a.inset(-1.0, 0.0));
        for (l, r) in marked {
            self.p.fill(rect(a.x + l - shift, a.cy() - size * 0.75, r - l, size * 1.5), 4.0, self.c.accent.alpha(0.35));
        }
        if !shown.is_empty() {
            self.p.typed(&shown, rect(a.x - shift, a.y, wide, a.h), size, 400, self.c.text, rtl);
        }
        for (l, r) in preedit.map(pieces).unwrap_or_default() {
            let y = a.cy() + size * 0.65;
            self.p.fill(rect(a.x + l - shift, y, (r - l).max(2.0), 1.5), 0.75, self.c.accent.alpha(0.85));
        }
        self.p.unclip();
        if on {
            self.out.caret = Some(rect(a.x + caret - shift, a.cy() - size * 0.7, 1.6, size * 1.4));
        }
    }
    /// Draw an app or file picture, or its first letter until it arrives.
    pub fn picture(&self, i: &IconRef, r: Rect) {
        // Out of sight there is no need to load anything either.
        if !self.p.sees(r) {
            return;
        }
        let (k, b) = match i {
            IconRef::Glyph(gl) => return self.p.icon(*gl, r, r.h * 0.56, self.c.text),
            IconRef::App(k) => (k, self.st.app_icon(k)),
            IconRef::File(k) => (k, self.st.icon(k)),
            IconRef::Site(u) => {
                let fav = self.st.icon(&crate::icons::favicon_key(u));
                if let Some(b) = fav {
                    return self.p.image_fit(&b, r, 1.0);
                }
                return self.p.icon(g::GLOBE, r, r.h * 0.56, self.c.text);
            }
        };
        match b {
            Some(b) => self.p.image_fit(&b, r, 1.0),
            None => letter(self.p, &self.c, &self.st.app_name(k), r),
        }
    }
    /// The title of a notification, and the website it comes from. A website writes the title itself, but not its address, so
    /// a long title never pushes that out.
    pub fn headline(&self, title: &str, site: Option<&str>, r: Rect, size: f32) {
        let Some(site) = site else { return self.text(title, r, size, 600, self.c.text) };
        let wide = |s: &str| self.p.measure(s, 11.5, 400).ceil() + 2.0;
        let w = wide(site).min(r.w * 0.5);
        let mut site = site.to_string();
        // The end of an address tells whose it is.
        while wide(&site) > w && !site.contains(' ') && site.chars().count() > 2 {
            site = format!("…{}", site.chars().skip(2).collect::<String>());
        }
        let t = (self.p.measure(title, size, 600).ceil() + 2.0).min(r.w - w - 8.0);
        self.text(title, rect(r.x, r.y, t, r.h), size, 600, self.c.text);
        self.text(&site, rect(r.x + t + 8.0, r.y + 1.0, w, r.h), 11.5, 400, self.c.dim);
    }
    /// Who a notification is from: their picture with the app in the corner, or just the app.
    pub fn sender(&self, n: &smooth_platform::notify::Note, r: Rect) {
        let app = if n.aumid.is_empty() { IconRef::Glyph(g::BELL) } else { IconRef::App(self.st.sender(n)) };
        match n.face.as_ref().filter(|_| self.p.sees(r)).and_then(|f| Some((self.st.icon(&format!("{}{}", crate::icons::FACE, f.path))?, f.round))) {
            Some((b, round)) => {
                self.p.image(&b, r, if round { r.h / 2.0 } else { r.h * 0.26 }, 1.0);
                if !n.aumid.is_empty() {
                    let s = (r.h * 0.5).round();
                    self.picture(&app, rect(r.right() - s + 3.0, r.bottom() - s + 3.0, s, s));
                }
            }
            None => self.picture(&app, r),
        }
    }
    pub fn empty(&self, r: Rect, glyph: char, title: &str, sub: &str) {
        let a = r.center(r.w - 40.0, 78.0);
        self.p.icon(glyph, rect(a.x, a.y, a.w, 26.0), 22.0, self.c.faint);
        self.center(title, rect(a.x, a.y + 32.0, a.w, 20.0), 13.0, 600, self.c.dim);
        self.center(sub, rect(a.x, a.y + 52.0, a.w, 18.0), 12.0, 400, self.c.faint);
    }
}

/// In a contrast theme the outline shows the shape, and the fill is the background text is meant for.
fn plate(p: &Painter, c: &Palette, r: Rect, radius: f32, col: Color) {
    match c.edge {
        Some(e) => {
            p.fill(r, radius, c.solid);
            p.stroke(r, radius, 1.0, e);
        }
        None => p.fill(r, radius, col),
    }
}

pub fn letter(p: &Painter, c: &Palette, name: &str, r: Rect) {
    plate(p, c, r, r.h * 0.26, c.track);
    let l: String = name.chars().next().unwrap_or('?').to_uppercase().collect();
    p.text(&l, r, Ui::style(r.h * 0.5, 600, c.dim, Align::Center));
}

pub fn draw_sprite(p: &Painter, c: &Palette, d: &Drawn, r: Rect) {
    match d {
        Drawn::Icon(b, o) => p.image_fit(b, r, *o),
        Drawn::Dot(col) => p.fill(r, r.h / 2.0, *col),
        Drawn::Art(art) => draw_art(p, r, *art, c.accent, c.accent.mix(c.text, 0.55)),
        Drawn::Input(native) => {
            let s = r.h.min(r.w);
            let b = rect(r.cx() - s * 0.34, r.cy() - s * 0.34, s * 0.68, s * 0.68);
            let q = s * 0.17;
            if *native {
                p.fill(b, q, c.accent);
                p.text("中", b, Ui::style(s * 0.40, 700, c.on_accent, Align::Center));
            } else {
                p.fill(b, q, c.track);
                p.stroke(b, q, (s * 0.05).max(1.0), c.accent);
                p.text("A", b, Ui::style(s * 0.38, 700, c.accent, Align::Center));
            }
        }
        // Four drops around a point, or four squares; the same in every language.
        Drawn::Mark | Drawn::Squares => {
            for (dx, dy) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                let s = r.h * 0.285;
                let q = rect(r.cx() + if dx < 0.0 { -s - 1.0 } else { 1.0 }, r.cy() + if dy < 0.0 { -s - 1.0 } else { 1.0 }, s, s);
                let (round, colour) = match d {
                    Drawn::Squares => (0.0, c.text),
                    _ => (s * 0.38, if (dx * dy > 0.0) != p.mirrored() { c.accent } else { c.accent.mix(c.text, 0.55) }),
                };
                p.fill(q, round, colour);
            }
        }
        // A rounded magnifier in the two tones of the mark: the lens ring in the accent, the handle in its companion.
        Drawn::Search => {
            let s = r.h.min(r.w);
            let (x, y) = (r.x + (r.w - s) / 2.0, r.y + (r.h - s) / 2.0);
            let (cx, cy) = (x + s * 0.43, y + s * 0.43);
            let outer = s * 0.285;
            let thick = s * 0.125;
            p.ring(cx, cy, outer, thick, 1.0, c.accent, c.accent);
            let second = c.accent.mix(c.text, 0.5);
            // The handle runs to the lower right and is drawn as close round drops, so both ends are rounded.
            let from = (cx + outer * 0.78, cy + outer * 0.78);
            let to = (x + s * 0.86, y + s * 0.86);
            let steps = 14;
            for i in 0..=steps {
                let t = i as f32 / steps as f32;
                p.circle(from.0 + (to.0 - from.0) * t, from.1 + (to.1 - from.1) * t, thick * 0.5, second);
            }
        }
        // Three filled rounded marks with a line after each, as in the Fluent list glyph: the marks wear the accent,
        // the lines its companion tone.
        Drawn::Tray => {
            let s = r.h.min(r.w);
            let (x, y) = (r.x + (r.w - s) / 2.0, r.y + (r.h - s) / 2.0);
            let second = c.accent.mix(c.text, 0.55);
            let (dot, thick) = (s * 0.205, s * 0.155);
            for k in 0..3 {
                let cy = y + s * (0.21 + k as f32 * 0.29);
                p.fill(rect(x + s * 0.12, cy - dot / 2.0, dot, dot), dot * 0.26, c.accent);
                let left = x + s * 0.43;
                p.fill(rect(left, cy - thick / 2.0, x + s * 0.88 - left, thick), thick / 2.0, second);
            }
        }
        // A filled monitor after the Fluent screen glyph: frame, legs and foot in the accent, the screen in its
        // companion tone.
        Drawn::Desk => {
            let s = r.h.min(r.w);
            let (x, y) = (r.x + (r.w - s) / 2.0, r.y + (r.h - s) / 2.0);
            let second = c.accent.mix(c.text, 0.55);
            let body = rect(x + s * 0.08, y + s * 0.09, s * 0.84, s * 0.62);
            p.fill(body, s * 0.13, c.accent);
            p.fill(body.inset(s * 0.10, s * 0.105), s * 0.065, second);
            let leg = s * 0.085;
            for cx in [x + s * 0.39, x + s * 0.61] {
                p.fill(rect(cx - leg / 2.0, y + s * 0.70, leg, s * 0.16), leg * 0.2, c.accent);
            }
            p.fill(rect(x + s * 0.25, y + s * 0.82, s * 0.50, s * 0.095), s * 0.0475, c.accent);
        }
    }
}

/// `1,5 GB` style, short.
pub fn bytes(n: u64) -> String {
    let n = n as f64;
    let (v, u) = match n {
        n if n >= 1e12 => (n / 1099511627776.0, "TB"),
        n if n >= 1e9 => (n / 1073741824.0, "GB"),
        n if n >= 1e6 => (n / 1048576.0, "MB"),
        _ => (n / 1024.0, "KB"),
    };
    let s = if v >= 100.0 || u == "KB" { format!("{v:.0}") } else { tenths(v) };
    format!("{s} {}", smooth_core::i18n::tr(u))
}
/// With a digit after the point, unless that is a zero: `1.5`, but `80`.
pub fn tenths(v: f64) -> String {
    let s = format!("{v:.1}");
    match s.strip_suffix(".0") {
        Some(whole) => whole.into(),
        None if smooth_core::i18n::decimal_comma() => s.replace('.', ","),
        None => s,
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use smooth_core::edit::{Preedit, TextBox};
    use windows::System::DispatcherQueueController;
    use windows::Win32::System::WinRT::*;

    /// Draws views out of sight, to see what they record.
    pub struct Easel {
        gfx: Rc<smooth_compose::Gfx>,
        _queue: DispatcherQueueController,
    }
    impl Easel {
        pub fn new() -> Self {
            // Every test has a thread of its own. When the last one that draws ends, Windows unloads the compositor, although some of its
            // own threads are still in it, and a test that takes longer dies with them. Somebody using COM all the time keeps it.
            static STAYS: std::sync::Once = std::sync::Once::new();
            STAYS.call_once(|| {
                let _ = unsafe { windows::Win32::System::Com::CoIncrementMTAUsage() };
            });
            // The compositor wants a queue on its thread.
            let queue = DispatcherQueueOptions { dwSize: size_of::<DispatcherQueueOptions>() as u32, threadType: DQTYPE_THREAD_CURRENT, apartmentType: DQTAT_COM_STA };
            let _queue = unsafe { CreateDispatcherQueueController(queue) }.unwrap();
            Self { gfx: smooth_compose::Gfx::new().unwrap(), _queue }
        }
        pub fn draw(&self, st: &State, ctx: Ctx, (w, h): (f32, f32), view: impl FnOnce(&mut Ui)) -> Out {
            let mut out = Out::default();
            let paint = |p: &mut Painter| {
                p.inner(rect(0.0, 0.0, w, h), |p| {
                    let mut ui = Ui::new(p, st, ctx);
                    view(&mut ui);
                    out = ui.done();
                })
            };
            self.gfx.offscreen(w.ceil() as u32, h.ceil() as u32, 1.0, paint).unwrap();
            out
        }
    }
    pub fn state() -> State {
        State::new(Default::default(), smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None })
    }
    pub fn screen(h: f32) -> Ctx {
        Ctx { apps: 0, monitor: 0, w: 1920.0, h, keyboard: None }
    }

    #[test]
    fn the_plus_adds_what_was_typed() {
        let easel = Easel::new();
        let mut st = state();
        // Whether a click on the sign adds, and one on the text beside it.
        let adds = |st: &State, glyph| {
            let out = easel.draw(st, screen(1080.0), (300.0, 40.0), |ui| ui.field(rect(0.0, 0.0, 300.0, 40.0), Field::Agenda, "Add", Some(glyph), 13.0));
            [23.0, 60.0].map(|x| out.spots.iter().rfind(|s| s.r.contains(x, 20.0)).is_some_and(|s| matches!(s.act, Act::Submit(Field::Agenda))))
        };
        assert_eq!(adds(&st, g::ADD), [false, false], "nothing to add yet");
        st.drafts.insert(Field::Agenda, TextBox::new("  "));
        assert_eq!(adds(&st, g::ADD), [false, false]);
        st.drafts.insert(Field::Agenda, TextBox::new("lunch 13:00"));
        assert_eq!(adds(&st, g::ADD), [true, false]);
        assert_eq!(adds(&st, g::SEARCH), [false, false], "only a plus adds");
        // An input method is not done with the word.
        st.drafts.get_mut(&Field::Agenda).unwrap().preedit = Some(Preedit { text: "に".into(), cursor: 1 });
        assert_eq!(adds(&st, g::ADD), [false, false]);
    }
    #[test]
    fn from_right_to_left_all_is_where_it_is_seen() {
        let easel = Easel::new();
        let mut st = state();
        let all = rect(0.0, 0.0, 300.0, 40.0);
        let view = |ui: &mut Ui| {
            let mut a = all;
            ui.spot(a.cut_left(50.0), "first", 8.0, Act::Focus);
            let song = a.cut_right(100.0);
            ui.spot(ui.fixed(rect(song.x, 0.0, 10.0, 40.0), song), "begins", 0.0, Act::Focus);
            ui.out.body = Some((a, 80.0));
        };
        let places = |st: &State| {
            let out = easel.draw(st, screen(1080.0), (300.0, 40.0), view);
            (out.spots[0].r.x, out.spots[1].r.x, out.body.unwrap().0.x)
        };
        assert_eq!(places(&st), (0.0, 200.0, 50.0));
        st.rtl = true;
        assert_eq!(places(&st), (250.0, 0.0, 100.0), "a song still begins on the left of its place");
    }
    #[test]
    fn the_caret_goes_the_way_the_text_is_read() {
        let easel = Easel::new();
        let mut st = state();
        st.field = Some(Field::Agenda);
        let mut caret = |rtl: bool, text: &str, at: usize| {
            let mut t = TextBox::new(text);
            t.place(at, false);
            st.rtl = rtl;
            st.drafts.insert(Field::Agenda, t);
            easel.draw(&st, screen(1080.0), (300.0, 40.0), |ui| ui.edit(rect(0.0, 0.0, 300.0, 40.0), Field::Agenda, "", 13.0)).caret.unwrap()
        };
        let sh = smooth_compose::Gfx::fonts().unwrap();
        let near = |a: f32, b: f32| assert!((a - b).abs() < 0.1, "{a} is not {b}");
        for (text, rtl) in [("lunch 13:00", false), ("غداء 13:00", true)] {
            let (n, wide) = (text.chars().count(), sh.typed(text, 13.0, 400, rtl));
            // The first letter is on one side, the end on the other.
            let ends = if rtl { [wide, 0.0] } else { [0.0, wide] };
            near(caret(false, text, 0).x, ends[0]);
            near(caret(false, text, n).x, ends[1]);
            // In a mirrored layout the text stands at the right edge, but is itself what it was.
            near(caret(true, text, 0).right(), 300.0 - wide + ends[0]);
            near(caret(true, text, n).right(), 300.0 - wide + ends[1]);
        }
        // A click puts it back where it stood.
        for (text, rtl) in [("lunch 13:00", false), ("سلام بر همه", true), ("مرحبا", true)] {
            for i in 0..=text.chars().count() {
                assert_eq!(sh.char_at(text, 13.0, 400, sh.caret_at(text, 13.0, 400, i, rtl), rtl), i, "{text}");
            }
            assert_eq!(sh.pieces(text, 13.0, 400, (0, 3), rtl).len(), 1);
        }
        // A name in Latin letters is marked in a piece of its own.
        assert!(sh.pieces("هذا Smooth هنا", 13.0, 400, (2, 6), true).len() > 1);
        assert_eq!(sh.pieces("Smooth", 13.0, 400, (2, 2), false), []);
    }
}
