//! Contains unimplemented function definitions

/// Creates exported functions that does nothing except log when it has been called from a list of names
macro_rules! define_skeletons {
    ($func_name:ident) => {
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $func_name() -> u64 {
            // let name = stringify!($func_name);
            // if (![
            //     "SDL_GetMouseState",
            //     "SDL_SetHint",
            //     "SDL_LockAudio",
            //     "SDL_UnlockAudio",
            //     "SDL_GetModState",
            //     "SDL_ShowCursor",
            //     "SDL_Delay",
            //     "SDL_LockSurface",
            //     "SDL_UnlockSurface",
            //     "SDL_NumJoysticks",
            //     "SDL_GameControllerAddMapping",
            //     "SDL_GL_SetAttribute"
            // ].contains(&name)) {
            //     println!("[skeleton]: {}", stringify!($func_name));
            // }
            0
        }
    };

    ($e:ident, $($es:ident),+) => {
        define_skeletons! { $e }
        define_skeletons! { $($es),+ }
    };
}

define_skeletons!(
    // SDL_CreateWindow,
    // SDL_DestroyWindow,
    // SDL_GetKeyboardState
    // SDL_GetWindowSize,
    // SDL_GetWindowSurface,
    // SDL_CreateTexture,
    // SDL_Init,
    // SDL_GetTicks,
    // SDL_UpdateWindowSurface,
    // SDL_PollEvent,
    // SDL_GetKeyboardFocus,
    // SDL_GetKeyFromScancode,
    // SDL_GetScancodeName,
    SDL_UnlockSurface,
    SDL_CreateRenderer,
    SDL_GetNumVideoDisplays,
    SDL_RenderPresent,
    SDL_GL_DeleteContext,
    SDL_GetCurrentAudioDriver,
    SDL_LockAudio,
    SDL_GetWindowID,
    SDL_GetNumAudioDrivers,
    SDL_UnlockAudio,
    SDL_GetDisplayBounds,
    SDL_GL_CreateContext,
    SDL_GetClipboardText,
    SDL_JoystickInstanceID,
    SDL_GetVersion,
    SDL_GameControllerGetAttached,
    SDL_DestroyRenderer,
    SDL_JoystickClose,
    SDL_JoystickOpen,
    SDL_JoystickNumAxes,
    SDL_GameControllerGetAxis,
    SDL_GetDisplayName,
    SDL_free,
    SDL_SetWindowGrab,
    SDL_GetCurrentDisplayMode,
    SDL_GetCurrentVideoDriver,
    SDL_GetNumVideoDrivers,
    SDL_NumJoysticks,
    SDL_GameControllerAddMapping,
    SDL_DestroyTexture,
    SDL_Delay,
    SDL_GetError,
    SDL_UpdateTexture,
    SDL_WarpMouseInWindow,
    SDL_PauseAudio,
    SDL_CreateThread,
    SDL_GetModState,
    SDL_GetDisplayMode,
    SDL_GetRenderDriverInfo,
    SDL_GameControllerOpen,
    SDL_InitSubSystem,
    SDL_FreeSurface,
    SDL_RenderClear,
    SDL_JoystickGetAxis,
    SDL_JoystickNumBalls,
    SDL_CreateRGBSurfaceFrom,
    SDL_GameControllerGetButton,
    SDL_GameControllerClose,
    SDL_JoystickNumButtons,
    SDL_RenderCopy,
    SDL_SetWindowIcon,
    SDL_GameControllerNameForIndex,
    SDL_GetNumDisplayModes,
    SDL_JoystickNameForIndex,
    SDL_LockSurface,
    SDL_GetNumRenderDrivers,
    SDL_SetRenderDrawColor,
    SDL_GetRendererInfo,
    SDL_GetWindowPosition,
    SDL_DetachThread,
    SDL_OpenAudio,
    SDL_JoystickGetButton,
    SDL_GetMouseState,
    SDL_GameControllerMapping,
    SDL_GetDesktopDisplayMode,
    SDL_ClearError,
    SDL_GetWindowDisplayIndex,
    SDL_GL_SetAttribute,
    SDL_SetHint,
    SDL_SetWindowTitle,
    SDL_GetAudioDriver,
    SDL_SetClipboardText,
    SDL_IsGameController,
    SDL_HasClipboardText,
    SDL_GameControllerGetJoystick,
    SDL_GetVideoDriver,
    SDL_RaiseWindow,
    SDL_ShowCursor
);
