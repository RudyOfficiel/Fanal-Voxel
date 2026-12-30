// Icône de la barre des tâches sous Windows, en plus de `with_window_icon` et
// `with_taskbar_icon`.
//
// La barre des tâches peut garder l'icône générique quand le fil de l'interface est
// occupé au démarrage (création du moteur graphique) : sa demande d'icône
// (`WM_GETICON`) n'arrive pas à temps. En posant la même icône sur la classe de
// fenêtre (`GCLP_HICON`, `GCLP_HICONSM`), le shell la lit dans la classe, sans
// attendre le fil. L'icône vient de la ressource `RT_GROUP_ICON` numéro 1 du
// programme (`icone.ico` intégrée par `build.rs`), chargée aux tailles système.
//
// Inclus par `crates/fanal-client/src/lancement.rs` (jeu) et `launcher/src/main.rs` (launcher).

use std::ffi::c_void;
use winit::raw_window_handle::HasWindowHandle;

const WM_SETICON: u32 = 0x0080;
const ICON_SMALL: usize = 0;
const ICON_BIG: usize = 1;
const GCLP_HICON: i32 = -14;
const GCLP_HICONSM: i32 = -34;

#[cfg(windows)]
mod sys {
    use std::ffi::c_void;
    pub const IMAGE_ICON: u32 = 1;
    pub const LR_DEFAULTCOLOR: u32 = 0;
    pub const SM_CXICON: i32 = 11;
    pub const SM_CYICON: i32 = 12;
    pub const SM_CXSMICON: i32 = 49;
    pub const SM_CYSMICON: i32 = 50;
    #[link(name = "user32")]
    extern "system" {
        #[link_name = "GetSystemMetrics"]
        pub fn get_system_metrics(n: i32) -> i32;
        #[link_name = "LoadImageW"]
        pub fn load_image_w(
            module: *mut c_void,
            nom: *const u16,
            genre: u32,
            cx: i32,
            cy: i32,
            drapeaux: u32,
        ) -> *mut c_void;
        #[link_name = "SendMessageW"]
        pub fn send_message_w(hwnd: *mut c_void, msg: u32, wparam: usize, lparam: isize) -> isize;
        #[cfg(target_pointer_width = "64")]
        #[link_name = "SetClassLongPtrW"]
        pub fn set_class_long_ptr_w(hwnd: *mut c_void, index: i32, valeur: isize) -> isize;
        #[cfg(target_pointer_width = "32")]
        #[link_name = "SetClassLongW"]
        pub fn set_class_long_w(hwnd: *mut c_void, index: i32, valeur: i32) -> i32;
    }
    #[link(name = "kernel32")]
    extern "system" {
        #[link_name = "GetModuleHandleW"]
        pub fn get_module_handle_w(nom: *const u16) -> *mut c_void;
    }
}

// Hors Windows, mêmes signatures sans effet : le code reste vérifié à la compilation.
#[cfg(not(windows))]
mod sys {
    use std::ffi::c_void;
    pub const IMAGE_ICON: u32 = 1;
    pub const LR_DEFAULTCOLOR: u32 = 0;
    pub const SM_CXICON: i32 = 11;
    pub const SM_CYICON: i32 = 12;
    pub const SM_CXSMICON: i32 = 49;
    pub const SM_CYSMICON: i32 = 50;
    pub unsafe fn get_system_metrics(_: i32) -> i32 {
        0
    }
    pub unsafe fn get_module_handle_w(_: *const u16) -> *mut c_void {
        std::ptr::null_mut()
    }
    pub unsafe fn load_image_w(
        _: *mut c_void,
        _: *const u16,
        _: u32,
        _: i32,
        _: i32,
        _: u32,
    ) -> *mut c_void {
        std::ptr::null_mut()
    }
    pub unsafe fn send_message_w(_: *mut c_void, _: u32, _: usize, _: isize) -> isize {
        0
    }
    pub unsafe fn set_class_long_ptr_w(_: *mut c_void, _: i32, _: isize) -> isize {
        0
    }
    #[cfg(target_pointer_width = "32")]
    pub unsafe fn set_class_long_w(_: *mut c_void, _: i32, _: i32) -> i32 {
        0
    }
}

/// Pose l'icône du programme sur la classe de fenêtre et sur la fenêtre (`ICON_BIG`
/// pour la barre des tâches, `ICON_SMALL` pour la barre de titre). Ne fait rien
/// hors Windows ou si la fenêtre n'est pas Win32.
pub fn poser_icone_classe(win: &winit::window::Window) {
    let Ok(h) = win.window_handle() else {
        return;
    };
    let winit::raw_window_handle::RawWindowHandle::Win32(h) = h.as_raw() else {
        return;
    };
    let hwnd = h.hwnd.get() as *mut c_void;
    unsafe {
        let module = sys::get_module_handle_w(std::ptr::null());
        let charger = |cx: i32, cy: i32| {
            sys::load_image_w(
                module,
                // MAKEINTRESOURCEW(1) : identifiant du groupe d'icônes RT_GROUP_ICON
                std::ptr::without_provenance::<u16>(1),
                sys::IMAGE_ICON,
                cx.max(16),
                cy.max(16),
                sys::LR_DEFAULTCOLOR,
            )
        };
        let grand = charger(
            sys::get_system_metrics(sys::SM_CXICON),
            sys::get_system_metrics(sys::SM_CYICON),
        );
        if grand.is_null() {
            return;
        }
        let mut petit = charger(
            sys::get_system_metrics(sys::SM_CXSMICON),
            sys::get_system_metrics(sys::SM_CYSMICON),
        );
        if petit.is_null() {
            petit = grand;
        }
        sys::send_message_w(hwnd, WM_SETICON, ICON_BIG, grand as isize);
        sys::send_message_w(hwnd, WM_SETICON, ICON_SMALL, petit as isize);
        // Icônes chargées par LoadImage : elles restent valides pour la classe jusqu'à
        // la fin du programme (aucun DestroyIcon).
        #[cfg(target_pointer_width = "64")]
        {
            sys::set_class_long_ptr_w(hwnd, GCLP_HICON, grand as isize);
            sys::set_class_long_ptr_w(hwnd, GCLP_HICONSM, petit as isize);
        }
        #[cfg(target_pointer_width = "32")]
        {
            sys::set_class_long_w(hwnd, GCLP_HICON, grand as i32);
            sys::set_class_long_w(hwnd, GCLP_HICONSM, petit as i32);
        }
    }
}
