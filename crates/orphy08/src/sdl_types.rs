#![allow(non_camel_case_types, dead_code)]

use enum_iterator::Sequence;

#[repr(C)]
pub struct SDL_Surface {
    _pad: [u8; 16],
    /** The width of the surface, read-only. */
    w: i32,
    /** The height of the surface, read-only. */
    h: i32,
    /** The distance in bytes between rows of pixels, read-only */
    pitch: i32,
    /** A pointer to the pixels of the surface, the pixels are writeable if non-NULL */
    pub pixels: *const u8,
    /** Application reference count, used when freeing surface */
    refcount: i32,
    _pad2: [u8; 150 + 96],
}
impl SDL_Surface {
    pub const fn new(ptr: *mut u8) -> Self {
        Self {
            _pad: [0; _],
            _pad2: [0; _],
            w: 128,
            h: 128,
            pitch: 128 * 4,
            pixels: ptr,
            refcount: 1,
        }
    }
}

unsafe impl Sync for SDL_Surface {}
unsafe impl Send for SDL_Surface {}

#[repr(C)]
pub struct SDL_KeyboardEvent {
    /** SDL_KEYDOWN or SDL_KEYUP */
    pub ty: SDL_EventType,
    /** In milliseconds, populated using SDL_GetTicks() */
    pub timestamp: u32,
    /** The window with keyboard focus, if any */
    pub window_id: u32,
    pub pressed_state: bool,
    /** Non-zero if this is a key repeat */
    pub repeat: u8,
    pub padding2: u8,
    pub padding3: u8,
    /** The key that was pressed or released */
    pub keysym: SDL_Keysym,
    pub padding4: [u8; 24],
}

#[repr(C)]
pub struct SDL_Keysym {
    /** SDL physical key code - see SDL_Scancode for details */
    pub scancode: SDL_Scancode,
    /** SDL virtual key code - see SDL_Keycode for details */
    pub sym: SDL_KeyCode,
    /** current key modifiers - see SDL_Keymod for details */
    pub mod_: u16,
    pub unused: u32,
}

#[repr(C)]
pub enum SDL_EventType {
    /** Unused (do not remove) */
    SDL_FIRSTEVENT = 0,

    /* Application events */
    /** User-requested quit */
    SDL_QUIT = 0x100,

    /* These application events have special meaning on iOS, see README-ios.md for details */
    /** The application is being terminated by the OS
         Called on iOS in applicationWillTerminate()
         Called on Android in onDestroy()
    */
    SDL_APP_TERMINATING,
    /** The application is low on memory, free memory if possible.
         Called on iOS in applicationDidReceiveMemoryWarning()
         Called on Android in onLowMemory()
    */
    SDL_APP_LOWMEMORY,
    /** The application is about to enter the background
         Called on iOS in applicationWillResignActive()
         Called on Android in onPause()
    */
    SDL_APP_WILLENTERBACKGROUND,
    /** The application did enter the background and may not get CPU for some time
         Called on iOS in applicationDidEnterBackground()
         Called on Android in onPause()
    */
    SDL_APP_DIDENTERBACKGROUND,
    /** The application is about to enter the foreground
         Called on iOS in applicationWillEnterForeground()
         Called on Android in onResume()
    */
    SDL_APP_WILLENTERFOREGROUND,
    /** The application is now interactive
         Called on iOS in applicationDidBecomeActive()
         Called on Android in onResume()
    */
    SDL_APP_DIDENTERFOREGROUND,

    /** The user's locale preferences have changed. */
    SDL_LOCALECHANGED,

    /* Display events */
    /** Display state change */
    SDL_DISPLAYEVENT = 0x150,

    /* Window events */
    /** Window state change */
    SDL_WINDOWEVENT = 0x200,

    /** System specific event */
    SDL_SYSWMEVENT,

    /* Keyboard events */
    /** Key pressed */
    SDL_KEYDOWN = 0x300,

    /** Key released */
    SDL_KEYUP,

    /** Keyboard text editing (composition) */
    SDL_TEXTEDITING,

    /** Keyboard text input */
    SDL_TEXTINPUT,

    /** Keymap changed due to a system event such as an
         input language or keyboard layout change.
    */
    SDL_KEYMAPCHANGED,
    /** Extended keyboard text editing (composition) */
    SDL_TEXTEDITING_EXT,

    /* Mouse events */
    /** Mouse moved */
    SDL_MOUSEMOTION = 0x400,

    /** Mouse button pressed */
    SDL_MOUSEBUTTONDOWN,

    /** Mouse button released */
    SDL_MOUSEBUTTONUP,

    /** Mouse wheel motion */
    SDL_MOUSEWHEEL,

    /* Joystick events */
    /** Joystick axis motion */
    SDL_JOYAXISMOTION = 0x600,

    /** Joystick trackball motion */
    SDL_JOYBALLMOTION,

    /** Joystick hat position change */
    SDL_JOYHATMOTION,

    /** Joystick button pressed */
    SDL_JOYBUTTONDOWN,

    /** Joystick button released */
    SDL_JOYBUTTONUP,

    /** A new joystick has been inserted into the system */
    SDL_JOYDEVICEADDED,

    /** An opened joystick has been removed */
    SDL_JOYDEVICEREMOVED,

    /** Joystick battery level change */
    SDL_JOYBATTERYUPDATED,

    /* Game controller events */
    /** Game controller axis motion */
    SDL_CONTROLLERAXISMOTION = 0x650,

    /** Game controller button pressed */
    SDL_CONTROLLERBUTTONDOWN,

    /** Game controller button released */
    SDL_CONTROLLERBUTTONUP,

    /** A new Game controller has been inserted into the system */
    SDL_CONTROLLERDEVICEADDED,

    /** An opened Game controller has been removed */
    SDL_CONTROLLERDEVICEREMOVED,

    /** The controller mapping was updated */
    SDL_CONTROLLERDEVICEREMAPPED,

    /** Game controller touchpad was touched */
    SDL_CONTROLLERTOUCHPADDOWN,

    /** Game controller touchpad finger was moved */
    SDL_CONTROLLERTOUCHPADMOTION,

    /** Game controller touchpad finger was lifted */
    SDL_CONTROLLERTOUCHPADUP,

    /** Game controller sensor was updated */
    SDL_CONTROLLERSENSORUPDATE,

    SDL_CONTROLLERUPDATECOMPLETE_RESERVED_FOR_SDL3,
    /** Game controller Steam handle has changed */
    SDL_CONTROLLERSTEAMHANDLEUPDATED,

    /* Touch events */
    SDL_FINGERDOWN = 0x700,
    SDL_FINGERUP,
    SDL_FINGERMOTION,

    /* Gesture events */
    SDL_DOLLARGESTURE = 0x800,
    SDL_DOLLARRECORD,
    SDL_MULTIGESTURE,

    /* Clipboard events */
    /** The clipboard or primary selection changed */
    SDL_CLIPBOARDUPDATE = 0x900,

    /* Drag and drop events */
    /** The system requests a file open */
    SDL_DROPFILE = 0x1000,

    /** text/plain drag-and-drop event */
    SDL_DROPTEXT,

    /** A new set of drops is beginning (NULL filename) */
    SDL_DROPBEGIN,

    /** Current set of drops is now complete (NULL filename) */
    SDL_DROPCOMPLETE,

    /* Audio hotplug events */
    /** A new audio device is available */
    SDL_AUDIODEVICEADDED = 0x1100,

    /** An audio device has been removed. */
    SDL_AUDIODEVICEREMOVED,

    /* Sensor events */
    /** A sensor was updated */
    SDL_SENSORUPDATE = 0x1200,

    /* Render events */
    /** The render targets have been reset and their contents need to be updated */
    SDL_RENDER_TARGETS_RESET = 0x2000,

    /** The device has been reset and all textures need to be recreated */
    SDL_RENDER_DEVICE_RESET,

    /* Internal events */
    /** Signals the end of an event poll cycle */
    SDL_POLLSENTINEL = 0x7F00,

    /** Events SDL_USEREVENT through SDL_LASTEVENT are for your use,
     *  and should be allocated with SDL_RegisterEvents()
     */
    SDL_USEREVENT = 0x8000,

    /**
     *  This last event is only for bounding internal arrays
     */
    SDL_LASTEVENT = 0xFFFF,
}

const fn scancode_to_keycode(key: SDL_Scancode) -> isize {
    let value = key as u32;
    value as isize | 1 << 30
}

#[repr(C)]
pub enum SDL_KeyCode {
    SDLK_UNKNOWN = 0,

    SDLK_RETURN = b'\r' as _,
    SDLK_ESCAPE = b'\x1B' as _,
    SDLK_BACKSPACE = 0x08,
    SDLK_TAB = b'\t' as _,
    SDLK_SPACE = b' ' as _,
    SDLK_EXCLAIM = b'!' as _,
    SDLK_QUOTEDBL = b'"' as _,
    SDLK_HASH = b'#' as _,
    SDLK_PERCENT = b'%' as _,
    SDLK_DOLLAR = b'$' as _,
    SDLK_AMPERSAND = b'&' as _,
    SDLK_QUOTE = b'\'' as _,
    SDLK_LEFTPAREN = b'(' as _,
    SDLK_RIGHTPAREN = b')' as _,
    SDLK_ASTERISK = b'*' as _,
    SDLK_PLUS = b'+' as _,
    SDLK_COMMA = b',' as _,
    SDLK_MINUS = b'-' as _,
    SDLK_PERIOD = b'.' as _,
    SDLK_SLASH = b'/' as _,
    SDLK_0 = b'0' as _,
    SDLK_1 = b'1' as _,
    SDLK_2 = b'2' as _,
    SDLK_3 = b'3' as _,
    SDLK_4 = b'4' as _,
    SDLK_5 = b'5' as _,
    SDLK_6 = b'6' as _,
    SDLK_7 = b'7' as _,
    SDLK_8 = b'8' as _,
    SDLK_9 = b'9' as _,
    SDLK_COLON = b':' as _,
    SDLK_SEMICOLON = b';' as _,
    SDLK_LESS = b'<' as _,
    SDLK_EQUALS = b'=' as _,
    SDLK_GREATER = b'>' as _,
    SDLK_QUESTION = b'?' as _,
    SDLK_AT = b'@' as _,

    /*
      Skip uppercase letters
    */
    SDLK_LEFTBRACKET = b'[' as _,
    SDLK_BACKSLASH = b'\\' as _,
    SDLK_RIGHTBRACKET = b']' as _,
    SDLK_CARET = b'^' as _,
    SDLK_UNDERSCORE = b'_' as _,
    SDLK_BACKQUOTE = b'`' as _,
    SDLK_a = b'a' as _,
    SDLK_b = b'b' as _,
    SDLK_c = b'c' as _,
    SDLK_d = b'd' as _,
    SDLK_e = b'e' as _,
    SDLK_f = b'f' as _,
    SDLK_g = b'g' as _,
    SDLK_h = b'h' as _,
    SDLK_i = b'i' as _,
    SDLK_j = b'j' as _,
    SDLK_k = b'k' as _,
    SDLK_l = b'l' as _,
    SDLK_m = b'm' as _,
    SDLK_n = b'n' as _,
    SDLK_o = b'o' as _,
    SDLK_p = b'p' as _,
    SDLK_q = b'q' as _,
    SDLK_r = b'r' as _,
    SDLK_s = b's' as _,
    SDLK_t = b't' as _,
    SDLK_u = b'u' as _,
    SDLK_v = b'v' as _,
    SDLK_w = b'w' as _,
    SDLK_x = b'x' as _,
    SDLK_y = b'y' as _,
    SDLK_z = b'z' as _,

    SDLK_CAPSLOCK = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_CAPSLOCK),

    SDLK_F1 = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_F1),
    SDLK_F2 = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_F2),
    SDLK_F3 = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_F3),
    SDLK_F4 = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_F4),
    SDLK_F5 = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_F5),
    SDLK_F6 = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_F6),
    SDLK_F7 = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_F7),
    SDLK_F8 = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_F8),
    SDLK_F9 = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_F9),
    SDLK_F10 = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_F10),
    SDLK_F11 = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_F11),
    SDLK_F12 = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_F12),

    SDLK_PRINTSCREEN = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_PRINTSCREEN),
    SDLK_SCROLLLOCK = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_SCROLLLOCK),
    SDLK_PAUSE = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_PAUSE),
    SDLK_INSERT = 99990, //SDL_SCANCODE_TO_KEYCODE(SDL_Scancode::SDL_SCANCODE_INSERT),
    SDLK_HOME = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_HOME),
    SDLK_PAGEUP = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_PAGEUP),
    SDLK_DELETE = b'\x7F' as _,
    SDLK_END = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_END),
    SDLK_PAGEDOWN = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_PAGEDOWN),
    SDLK_RIGHT = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_RIGHT),
    SDLK_LEFT = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_LEFT),
    SDLK_DOWN = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_DOWN),
    SDLK_UP = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_UP),

    SDLK_NUMLOCKCLEAR = 99991, //SDL_SCANCODE_TO_KEYCODE(SDL_Scancode::SDL_SCANCODE_NUMLOCKCLEAR),
    SDLK_KP_DIVIDE = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_KP_DIVIDE),
    SDLK_KP_MULTIPLY = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_KP_MULTIPLY),
    SDLK_KP_MINUS = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_KP_MINUS),
    SDLK_KP_PLUS = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_KP_PLUS),
    SDLK_KP_ENTER = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_KP_ENTER),
    SDLK_KP_1 = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_KP_1),
    SDLK_KP_2 = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_KP_2),
    SDLK_KP_3 = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_KP_3),
    SDLK_KP_4 = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_KP_4),
    SDLK_KP_5 = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_KP_5),
    SDLK_KP_6 = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_KP_6),
    SDLK_KP_7 = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_KP_7),
    SDLK_KP_8 = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_KP_8),
    SDLK_KP_9 = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_KP_9),
    SDLK_KP_0 = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_KP_0),
    SDLK_KP_PERIOD = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_KP_PERIOD),

    SDLK_APPLICATION = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_APPLICATION),
    SDLK_POWER = 99992, //SDL_SCANCODE_TO_KEYCODE(SDL_Scancode::SDL_SCANCODE_POWER),
    SDLK_KP_EQUALS = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_KP_EQUALS),
    SDLK_F13 = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_F13),
    SDLK_F14 = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_F14),
    SDLK_F15 = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_F15),
    SDLK_F16 = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_F16),
    SDLK_F17 = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_F17),
    SDLK_F18 = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_F18),
    SDLK_F19 = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_F19),
    SDLK_F20 = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_F20),
    SDLK_F21 = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_F21),
    SDLK_F22 = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_F22),
    SDLK_F23 = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_F23),
    SDLK_F24 = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_F24),
    SDLK_EXECUTE = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_EXECUTE),
    SDLK_HELP = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_HELP),
    SDLK_MENU = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_MENU),
    SDLK_SELECT = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_SELECT),
    SDLK_STOP = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_STOP),
    SDLK_AGAIN = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_AGAIN),
    SDLK_UNDO = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_UNDO),
    SDLK_CUT = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_CUT),
    SDLK_COPY = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_COPY),
    SDLK_PASTE = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_PASTE),
    SDLK_FIND = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_FIND),
    SDLK_MUTE = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_MUTE),
    SDLK_VOLUMEUP = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_VOLUMEUP),
    SDLK_VOLUMEDOWN = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_VOLUMEDOWN),
    SDLK_KP_COMMA = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_KP_COMMA),
    SDLK_KP_EQUALSAS400 = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_KP_EQUALSAS400),

    SDLK_ALTERASE = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_ALTERASE),
    SDLK_SYSREQ = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_SYSREQ),
    SDLK_CANCEL = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_CANCEL),
    SDLK_CLEAR = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_CLEAR),
    SDLK_PRIOR = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_PRIOR),
    SDLK_RETURN2 = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_RETURN2),
    SDLK_SEPARATOR = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_SEPARATOR),
    SDLK_OUT = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_OUT),
    SDLK_OPER = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_OPER),
    SDLK_CLEARAGAIN = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_CLEARAGAIN),
    SDLK_CRSEL = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_CRSEL),
    SDLK_EXSEL = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_EXSEL),

    SDLK_KP_00 = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_KP_00),
    SDLK_KP_000 = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_KP_000),
    SDLK_THOUSANDSSEPARATOR = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_THOUSANDSSEPARATOR),
    SDLK_DECIMALSEPARATOR = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_DECIMALSEPARATOR),
    SDLK_CURRENCYUNIT = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_CURRENCYUNIT),
    SDLK_CURRENCYSUBUNIT = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_CURRENCYSUBUNIT),
    SDLK_KP_LEFTPAREN = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_KP_LEFTPAREN),
    SDLK_KP_RIGHTPAREN = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_KP_RIGHTPAREN),
    SDLK_KP_LEFTBRACE = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_KP_LEFTBRACE),
    SDLK_KP_RIGHTBRACE = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_KP_RIGHTBRACE),
    SDLK_KP_TAB = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_KP_TAB),
    SDLK_KP_BACKSPACE = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_KP_BACKSPACE),
    SDLK_KP_A = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_KP_A),
    SDLK_KP_B = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_KP_B),
    SDLK_KP_C = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_KP_C),
    SDLK_KP_D = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_KP_D),
    SDLK_KP_E = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_KP_E),
    SDLK_KP_F = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_KP_F),
    SDLK_KP_XOR = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_KP_XOR),
    SDLK_KP_POWER = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_KP_POWER),
    SDLK_KP_PERCENT = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_KP_PERCENT),
    SDLK_KP_LESS = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_KP_LESS),
    SDLK_KP_GREATER = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_KP_GREATER),
    SDLK_KP_AMPERSAND = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_KP_AMPERSAND),
    SDLK_KP_DBLAMPERSAND = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_KP_DBLAMPERSAND),
    SDLK_KP_VERTICALBAR = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_KP_VERTICALBAR),
    SDLK_KP_DBLVERTICALBAR = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_KP_DBLVERTICALBAR),
    SDLK_KP_COLON = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_KP_COLON),
    SDLK_KP_HASH = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_KP_HASH),
    SDLK_KP_SPACE = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_KP_SPACE),
    SDLK_KP_AT = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_KP_AT),
    SDLK_KP_EXCLAM = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_KP_EXCLAM),
    SDLK_KP_MEMSTORE = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_KP_MEMSTORE),
    SDLK_KP_MEMRECALL = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_KP_MEMRECALL),
    SDLK_KP_MEMCLEAR = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_KP_MEMCLEAR),
    SDLK_KP_MEMADD = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_KP_MEMADD),
    SDLK_KP_MEMSUBTRACT = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_KP_MEMSUBTRACT),
    SDLK_KP_MEMMULTIPLY = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_KP_MEMMULTIPLY),
    SDLK_KP_MEMDIVIDE = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_KP_MEMDIVIDE),
    SDLK_KP_PLUSMINUS = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_KP_PLUSMINUS),
    SDLK_KP_CLEAR = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_KP_CLEAR),
    SDLK_KP_CLEARENTRY = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_KP_CLEARENTRY),
    SDLK_KP_BINARY = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_KP_BINARY),
    SDLK_KP_OCTAL = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_KP_OCTAL),
    SDLK_KP_DECIMAL = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_KP_DECIMAL),
    SDLK_KP_HEXADECIMAL = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_KP_HEXADECIMAL),

    SDLK_LCTRL = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_LCTRL),
    SDLK_LSHIFT = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_LSHIFT),
    SDLK_LALT = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_LALT),
    SDLK_LGUI = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_LGUI),
    SDLK_RCTRL = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_RCTRL),
    SDLK_RSHIFT = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_RSHIFT),
    SDLK_RALT = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_RALT),
    SDLK_RGUI = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_RGUI),

    SDLK_MODE = 99993, //SDL_SCANCODE_TO_KEYCODE(SDL_Scancode::SDL_SCANCODE_MODE),

    SDLK_AUDIONEXT = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_AUDIONEXT),
    SDLK_AUDIOPREV = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_AUDIOPREV),
    SDLK_AUDIOSTOP = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_AUDIOSTOP),
    SDLK_AUDIOPLAY = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_AUDIOPLAY),
    SDLK_AUDIOMUTE = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_AUDIOMUTE),
    SDLK_MEDIASELECT = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_MEDIASELECT),
    SDLK_WWW = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_WWW),
    SDLK_MAIL = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_MAIL),
    SDLK_CALCULATOR = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_CALCULATOR),
    SDLK_COMPUTER = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_COMPUTER),
    SDLK_AC_SEARCH = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_AC_SEARCH),
    SDLK_AC_HOME = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_AC_HOME),
    SDLK_AC_BACK = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_AC_BACK),
    SDLK_AC_FORWARD = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_AC_FORWARD),
    SDLK_AC_STOP = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_AC_STOP),
    SDLK_AC_REFRESH = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_AC_REFRESH),
    SDLK_AC_BOOKMARKS = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_AC_BOOKMARKS),

    SDLK_BRIGHTNESSDOWN = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_BRIGHTNESSDOWN),
    SDLK_BRIGHTNESSUP = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_BRIGHTNESSUP),
    SDLK_DISPLAYSWITCH = 99994, //SDL_SCANCODE_TO_KEYCODE(SDL_Scancode::SDL_SCANCODE_DISPLAYSWITCH),
    SDLK_KBDILLUMTOGGLE = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_KBDILLUMTOGGLE),
    SDLK_KBDILLUMDOWN = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_KBDILLUMDOWN),
    SDLK_KBDILLUMUP = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_KBDILLUMUP),
    SDLK_EJECT = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_EJECT),
    SDLK_SLEEP = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_SLEEP),
    SDLK_APP1 = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_APP1),
    SDLK_APP2 = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_APP2),

    SDLK_AUDIOREWIND = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_AUDIOREWIND),
    SDLK_AUDIOFASTFORWARD = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_AUDIOFASTFORWARD),

    SDLK_SOFTLEFT = 99995, //SDL_SCANCODE_TO_KEYCODE(SDL_Scancode::SDL_SCANCODE_SOFTLEFT),
    SDLK_SOFTRIGHT = 99996, //SDL_SCANCODE_TO_KEYCODE(SDL_Scancode::SDL_SCANCODE_SOFTRIGHT),
    SDLK_CALL = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_CALL),
    SDLK_ENDCALL = scancode_to_keycode(SDL_Scancode::SDL_SCANCODE_ENDCALL),
}

#[derive(Sequence, Debug, Clone, Copy)]
#[repr(C)]
pub enum SDL_Scancode {
    SDL_SCANCODE_UNKNOWN = 0,

    /**
     *  \name Usage page 0x07
     *
     *  These values are from usage page 0x07 (USB keyboard page).
     */
    /* @{ */
    SDL_SCANCODE_A = 4,
    SDL_SCANCODE_B = 5,
    SDL_SCANCODE_C = 6,
    SDL_SCANCODE_D = 7,
    SDL_SCANCODE_E = 8,
    SDL_SCANCODE_F = 9,
    SDL_SCANCODE_G = 10,
    SDL_SCANCODE_H = 11,
    SDL_SCANCODE_I = 12,
    SDL_SCANCODE_J = 13,
    SDL_SCANCODE_K = 14,
    SDL_SCANCODE_L = 15,
    SDL_SCANCODE_M = 16,
    SDL_SCANCODE_N = 17,
    SDL_SCANCODE_O = 18,
    SDL_SCANCODE_P = 19,
    SDL_SCANCODE_Q = 20,
    SDL_SCANCODE_R = 21,
    SDL_SCANCODE_S = 22,
    SDL_SCANCODE_T = 23,
    SDL_SCANCODE_U = 24,
    SDL_SCANCODE_V = 25,
    SDL_SCANCODE_W = 26,
    SDL_SCANCODE_X = 27,
    SDL_SCANCODE_Y = 28,
    SDL_SCANCODE_Z = 29,

    SDL_SCANCODE_1 = 30,
    SDL_SCANCODE_2 = 31,
    SDL_SCANCODE_3 = 32,
    SDL_SCANCODE_4 = 33,
    SDL_SCANCODE_5 = 34,
    SDL_SCANCODE_6 = 35,
    SDL_SCANCODE_7 = 36,
    SDL_SCANCODE_8 = 37,
    SDL_SCANCODE_9 = 38,
    SDL_SCANCODE_0 = 39,

    SDL_SCANCODE_RETURN = 40,
    SDL_SCANCODE_ESCAPE = 41,
    SDL_SCANCODE_BACKSPACE = 42,
    SDL_SCANCODE_TAB = 43,
    SDL_SCANCODE_SPACE = 44,

    SDL_SCANCODE_MINUS = 45,
    SDL_SCANCODE_EQUALS = 46,
    SDL_SCANCODE_LEFTBRACKET = 47,
    SDL_SCANCODE_RIGHTBRACKET = 48,
    /** Located at the lower left of the returnSDL_SCANCODE_BACKSLASH = 49,
     *   key on ISO keyboards and at the right end
     *   of the QWERTY row on ANSI keyboards.
     *   Produces REVERSE SOLIDUS (backslash) and
     *   VERTICAL LINE in a US layout, REVERSE
     *   SOLIDUS and VERTICAL LINE in a UK Mac
     *   layout, NUMBER SIGN and TILDE in a UK
     *   Windows layout, DOLLAR SIGN and POUND SIGN
     *   in a Swiss German layout, NUMBER SIGN and
     *   APOSTROPHE in a German layout, GRAVE
     *   ACCENT and POUND SIGN in a French Mac
     *   layout, and ASTERISK and MICRO SIGN in a
     *   French Windows layout.
     */
    /** ISO USB keyboards actually use this codeSDL_SCANCODE_NONUSHASH = 50,
     *   instead of 49 for the same key, but all
     *   OSes I've seen treat the two codes
     *   identically. So, as an implementor, unless
     *   your keyboard generates both of those
     *   codes and your OS treats them differently,
     *   you should generate SDL_SCANCODE_BACKSLASH
     *   instead of this code. As a user, you
     *   should not rely on this code because SDL
     *   will never generate it with most (all?)
     *   keyboards.
     */
    SDL_SCANCODE_SEMICOLON = 51,
    SDL_SCANCODE_APOSTROPHE = 52,
    /** Located in the top left corner (on both ANSISDL_SCANCODE_GRAVE = 53,
     *   and ISO keyboards). Produces GRAVE ACCENT and
     *   TILDE in a US Windows layout and in US and UK
     *   Mac layouts on ANSI keyboards, GRAVE ACCENT
     *   and NOT SIGN in a UK Windows layout, SECTION
     *   SIGN and PLUS-MINUS SIGN in US and UK Mac
     *   layouts on ISO keyboards, SECTION SIGN and
     *   DEGREE SIGN in a Swiss German layout (Mac:
     *   only on ISO keyboards), CIRCUMFLEX ACCENT and
     *   DEGREE SIGN in a German layout (Mac: only on
     *   ISO keyboards), SUPERSCRIPT TWO and TILDE in a
     *   French Windows layout, COMMERCIAL AT and
     *   NUMBER SIGN in a French Mac layout on ISO
     *   keyboards, and LESS-THAN SIGN and GREATER-THAN
     *   SIGN in a Swiss German, German, or French Mac
     *   layout on ANSI keyboards.
     */
    SDL_SCANCODE_COMMA = 54,
    SDL_SCANCODE_PERIOD = 55,
    SDL_SCANCODE_SLASH = 56,

    SDL_SCANCODE_CAPSLOCK = 57,

    SDL_SCANCODE_F1 = 58,
    SDL_SCANCODE_F2 = 59,
    SDL_SCANCODE_F3 = 60,
    SDL_SCANCODE_F4 = 61,
    SDL_SCANCODE_F5 = 62,
    SDL_SCANCODE_F6 = 63,
    SDL_SCANCODE_F7 = 64,
    SDL_SCANCODE_F8 = 65,
    SDL_SCANCODE_F9 = 66,
    SDL_SCANCODE_F10 = 67,
    SDL_SCANCODE_F11 = 68,
    SDL_SCANCODE_F12 = 69,

    SDL_SCANCODE_PRINTSCREEN = 70,
    SDL_SCANCODE_SCROLLLOCK = 71,
    SDL_SCANCODE_PAUSE = 72,
    /** insert on PC, help on some Mac keyboards (butSDL_SCANCODE_INSERT = 73,
    does send code 73, not 117) */
    SDL_SCANCODE_HOME = 74,
    SDL_SCANCODE_PAGEUP = 75,
    SDL_SCANCODE_DELETE = 76,
    SDL_SCANCODE_END = 77,
    SDL_SCANCODE_PAGEDOWN = 78,
    SDL_SCANCODE_RIGHT = 79,
    SDL_SCANCODE_LEFT = 80,
    SDL_SCANCODE_DOWN = 81,
    SDL_SCANCODE_UP = 82,

    /** num lock on PC, clear on Mac keyboardsSDL_SCANCODE_NUMLOCKCLEAR = 83,
     */
    SDL_SCANCODE_KP_DIVIDE = 84,
    SDL_SCANCODE_KP_MULTIPLY = 85,
    SDL_SCANCODE_KP_MINUS = 86,
    SDL_SCANCODE_KP_PLUS = 87,
    SDL_SCANCODE_KP_ENTER = 88,
    SDL_SCANCODE_KP_1 = 89,
    SDL_SCANCODE_KP_2 = 90,
    SDL_SCANCODE_KP_3 = 91,
    SDL_SCANCODE_KP_4 = 92,
    SDL_SCANCODE_KP_5 = 93,
    SDL_SCANCODE_KP_6 = 94,
    SDL_SCANCODE_KP_7 = 95,
    SDL_SCANCODE_KP_8 = 96,
    SDL_SCANCODE_KP_9 = 97,
    SDL_SCANCODE_KP_0 = 98,
    SDL_SCANCODE_KP_PERIOD = 99,

    /** This is the additional key that ISOSDL_SCANCODE_NONUSBACKSLASH = 100,
     *   keyboards have over ANSI ones,
     *   located between left shift and Y.
     *   Produces GRAVE ACCENT and TILDE in a
     *   US or UK Mac layout, REVERSE SOLIDUS
     *   (backslash) and VERTICAL LINE in a
     *   US or UK Windows layout, and
     *   LESS-THAN SIGN and GREATER-THAN SIGN
     *   in a Swiss German, German, or French
     *   layout. */
    /** windows contextual men, compose */
    SDL_SCANCODE_APPLICATION = 101,
    /** The USB document says this is a status flag,SDL_SCANCODE_POWER = 102,
     *   not a physical key - but some Mac keyboards
     *   do have a power key. */
    SDL_SCANCODE_KP_EQUALS = 103,
    SDL_SCANCODE_F13 = 104,
    SDL_SCANCODE_F14 = 105,
    SDL_SCANCODE_F15 = 106,
    SDL_SCANCODE_F16 = 107,
    SDL_SCANCODE_F17 = 108,
    SDL_SCANCODE_F18 = 109,
    SDL_SCANCODE_F19 = 110,
    SDL_SCANCODE_F20 = 111,
    SDL_SCANCODE_F21 = 112,
    SDL_SCANCODE_F22 = 113,
    SDL_SCANCODE_F23 = 114,
    SDL_SCANCODE_F24 = 115,
    SDL_SCANCODE_EXECUTE = 116,
    /** AL Integrated Help Center */
    SDL_SCANCODE_HELP = 117,
    /** Menu (show menu) */
    SDL_SCANCODE_MENU = 118,
    SDL_SCANCODE_SELECT = 119,
    /** AC Stop */
    SDL_SCANCODE_STOP = 120,
    /** AC Redo/Repeat */
    SDL_SCANCODE_AGAIN = 121,
    /** AC Undo */
    SDL_SCANCODE_UNDO = 122,
    /** AC Cut */
    SDL_SCANCODE_CUT = 123,
    /** AC Copy */
    SDL_SCANCODE_COPY = 124,
    /** AC Paste */
    SDL_SCANCODE_PASTE = 125,
    /** AC Find */
    SDL_SCANCODE_FIND = 126,
    SDL_SCANCODE_MUTE = 127,
    SDL_SCANCODE_VOLUMEUP = 128,
    SDL_SCANCODE_VOLUMEDOWN = 129,
    /* not sure whether there's a reason to enable these */
    /*     SDL_SCANCODE_LOCKINGCAPSLOCK = 130,  */
    /*     SDL_SCANCODE_LOCKINGNUMLOCK = 131, */
    /*     SDL_SCANCODE_LOCKINGSCROLLLOCK = 132, */
    SDL_SCANCODE_KP_COMMA = 133,
    SDL_SCANCODE_KP_EQUALSAS400 = 134,

    /** used on Asian keyboards, seeSDL_SCANCODE_INTERNATIONAL1 = 135,
    footnotes in USB doc */
    SDL_SCANCODE_INTERNATIONAL2 = 136,
    /** Yen */
    SDL_SCANCODE_INTERNATIONAL3 = 137,
    SDL_SCANCODE_INTERNATIONAL4 = 138,
    SDL_SCANCODE_INTERNATIONAL5 = 139,
    SDL_SCANCODE_INTERNATIONAL6 = 140,
    SDL_SCANCODE_INTERNATIONAL7 = 141,
    SDL_SCANCODE_INTERNATIONAL8 = 142,
    SDL_SCANCODE_INTERNATIONAL9 = 143,
    /** Hangul/English toggle */
    SDL_SCANCODE_LANG1 = 144,
    /** Hanja conversion */
    SDL_SCANCODE_LANG2 = 145,
    /** Katakana */
    SDL_SCANCODE_LANG3 = 146,
    /** Hiragana */
    SDL_SCANCODE_LANG4 = 147,
    /** Zenkaku/Hankaku */
    SDL_SCANCODE_LANG5 = 148,
    /** reserved */
    SDL_SCANCODE_LANG6 = 149,
    /** reserved */
    SDL_SCANCODE_LANG7 = 150,
    /** reserved */
    SDL_SCANCODE_LANG8 = 151,
    /** reserved */
    SDL_SCANCODE_LANG9 = 152,

    /** Erase-Eaze */
    SDL_SCANCODE_ALTERASE = 153,
    SDL_SCANCODE_SYSREQ = 154,
    /** AC Cancel */
    SDL_SCANCODE_CANCEL = 155,
    SDL_SCANCODE_CLEAR = 156,
    SDL_SCANCODE_PRIOR = 157,
    SDL_SCANCODE_RETURN2 = 158,
    SDL_SCANCODE_SEPARATOR = 159,
    SDL_SCANCODE_OUT = 160,
    SDL_SCANCODE_OPER = 161,
    SDL_SCANCODE_CLEARAGAIN = 162,
    SDL_SCANCODE_CRSEL = 163,
    SDL_SCANCODE_EXSEL = 164,

    SDL_SCANCODE_KP_00 = 176,
    SDL_SCANCODE_KP_000 = 177,
    SDL_SCANCODE_THOUSANDSSEPARATOR = 178,
    SDL_SCANCODE_DECIMALSEPARATOR = 179,
    SDL_SCANCODE_CURRENCYUNIT = 180,
    SDL_SCANCODE_CURRENCYSUBUNIT = 181,
    SDL_SCANCODE_KP_LEFTPAREN = 182,
    SDL_SCANCODE_KP_RIGHTPAREN = 183,
    SDL_SCANCODE_KP_LEFTBRACE = 184,
    SDL_SCANCODE_KP_RIGHTBRACE = 185,
    SDL_SCANCODE_KP_TAB = 186,
    SDL_SCANCODE_KP_BACKSPACE = 187,
    SDL_SCANCODE_KP_A = 188,
    SDL_SCANCODE_KP_B = 189,
    SDL_SCANCODE_KP_C = 190,
    SDL_SCANCODE_KP_D = 191,
    SDL_SCANCODE_KP_E = 192,
    SDL_SCANCODE_KP_F = 193,
    SDL_SCANCODE_KP_XOR = 194,
    SDL_SCANCODE_KP_POWER = 195,
    SDL_SCANCODE_KP_PERCENT = 196,
    SDL_SCANCODE_KP_LESS = 197,
    SDL_SCANCODE_KP_GREATER = 198,
    SDL_SCANCODE_KP_AMPERSAND = 199,
    SDL_SCANCODE_KP_DBLAMPERSAND = 200,
    SDL_SCANCODE_KP_VERTICALBAR = 201,
    SDL_SCANCODE_KP_DBLVERTICALBAR = 202,
    SDL_SCANCODE_KP_COLON = 203,
    SDL_SCANCODE_KP_HASH = 204,
    SDL_SCANCODE_KP_SPACE = 205,
    SDL_SCANCODE_KP_AT = 206,
    SDL_SCANCODE_KP_EXCLAM = 207,
    SDL_SCANCODE_KP_MEMSTORE = 208,
    SDL_SCANCODE_KP_MEMRECALL = 209,
    SDL_SCANCODE_KP_MEMCLEAR = 210,
    SDL_SCANCODE_KP_MEMADD = 211,
    SDL_SCANCODE_KP_MEMSUBTRACT = 212,
    SDL_SCANCODE_KP_MEMMULTIPLY = 213,
    SDL_SCANCODE_KP_MEMDIVIDE = 214,
    SDL_SCANCODE_KP_PLUSMINUS = 215,
    SDL_SCANCODE_KP_CLEAR = 216,
    SDL_SCANCODE_KP_CLEARENTRY = 217,
    SDL_SCANCODE_KP_BINARY = 218,
    SDL_SCANCODE_KP_OCTAL = 219,
    SDL_SCANCODE_KP_DECIMAL = 220,
    SDL_SCANCODE_KP_HEXADECIMAL = 221,

    SDL_SCANCODE_LCTRL = 224,
    SDL_SCANCODE_LSHIFT = 225,
    /** alt, option */
    SDL_SCANCODE_LALT = 226,
    /** windows, command (apple), meta */
    SDL_SCANCODE_LGUI = 227,
    SDL_SCANCODE_RCTRL = 228,
    SDL_SCANCODE_RSHIFT = 229,
    /** alt gr, option */
    SDL_SCANCODE_RALT = 230,
    /** windows, command (apple), meta */
    SDL_SCANCODE_RGUI = 231,

    /** I'm not sure if this is really not coveredSDL_SCANCODE_MODE = 257,    
     *   by any of the above, but since there's a
     *   special KMOD_MODE for it I'm adding it here
     */

    /* @} *//* Usage page 0x07 */

    /**
     *  \name Usage page 0x0C
     *
     *  These values are mapped from usage page 0x0C (USB consumer page).
     *  See https://usb.org/sites/default/files/hut1_2.pdf
     *
     *  There are way more keys in the spec than we can represent in the
     *  current scancode range, so pick the ones that commonly come up in
     *  real world usage.
     */
    /* @{ */
    SDL_SCANCODE_AUDIONEXT = 258,
    SDL_SCANCODE_AUDIOPREV = 259,
    SDL_SCANCODE_AUDIOSTOP = 260,
    SDL_SCANCODE_AUDIOPLAY = 261,
    SDL_SCANCODE_AUDIOMUTE = 262,
    SDL_SCANCODE_MEDIASELECT = 263,
    /** AL Internet Browser */
    SDL_SCANCODE_WWW = 264,
    SDL_SCANCODE_MAIL = 265,
    /** AL Calculator */
    SDL_SCANCODE_CALCULATOR = 266,
    SDL_SCANCODE_COMPUTER = 267,
    /** AC Search */
    SDL_SCANCODE_AC_SEARCH = 268,
    /** AC Home */
    SDL_SCANCODE_AC_HOME = 269,
    /** AC Back */
    SDL_SCANCODE_AC_BACK = 270,
    /** AC Forward */
    SDL_SCANCODE_AC_FORWARD = 271,
    /** AC Stop */
    SDL_SCANCODE_AC_STOP = 272,
    /** AC Refresh */
    SDL_SCANCODE_AC_REFRESH = 273,
    /** AC Bookmarks */
    SDL_SCANCODE_AC_BOOKMARKS = 274,

    /* @} *//* Usage page 0x0C */
    /**
     *  \name Walther keys
     *
     *  These are values that Christian Walther added (for mac keyboard?).
     */
    /* @{ */
    SDL_SCANCODE_BRIGHTNESSDOWN = 275,
    SDL_SCANCODE_BRIGHTNESSUP = 276,
    /** display mirroring/dual displaySDL_SCANCODE_DISPLAYSWITCH = 277,
    switch, video mode switch */
    SDL_SCANCODE_KBDILLUMTOGGLE = 278,
    SDL_SCANCODE_KBDILLUMDOWN = 279,
    SDL_SCANCODE_KBDILLUMUP = 280,
    SDL_SCANCODE_EJECT = 281,
    /** SC System Sleep */
    SDL_SCANCODE_SLEEP = 282,

    SDL_SCANCODE_APP1 = 283,
    SDL_SCANCODE_APP2 = 284,

    /* @} *//* Walther keys */
    /**
     *  \name Usage page 0x0C (additional media keys)
     *
     *  These values are mapped from usage page 0x0C (USB consumer page).
     */
    /* @{ */
    SDL_SCANCODE_AUDIOREWIND = 285,
    SDL_SCANCODE_AUDIOFASTFORWARD = 286,

    /* @} *//* Usage page 0x0C (additional media keys) */
    /**
     *  \name Mobile keys
     *
     *  These are values that are often used on mobile phones.
     */
    /* @{ */

    /** Usually situated below the display on phones andSDL_SCANCODE_SOFTLEFT = 287,
                                                                                                                                                                                                                                                                                                                                                                                                                                                  used as a multi-function feature key for selecting
                                                                                                                                                                                                                                                                                                                                                                                                                                                  a software defined function shown on the bottom left
                                                                                                                                                                                                                                                                                                                                                                                                                                                  of the display. */
    /** Usually situated below the display on phones andSDL_SCANCODE_SOFTRIGHT = 288,
                                                                                                                                                                                                                                                                                                                                                                                                                                                   used as a multi-function feature key for selecting
                                                                                                                                                                                                                                                                                                                                                                                                                                                   a software defined function shown on the bottom right
                                                                                                                                                                                                                                                                                                                                                                                                                                                   of the display. */
    /** Used for accepting phone calls. */
    SDL_SCANCODE_CALL = 289,
    /** Used for rejecting phone calls. */
    SDL_SCANCODE_ENDCALL = 290,

    /* @} *//* Mobile keys */

    /* Add any other keys here. */
    /** not a key, just marks the number of scancodes
    for array bounds */
    SDL_NUM_SCANCODES = 512,
}
