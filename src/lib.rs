#![feature(ptr_sub_ptr)]

use engage::{gamedata::{skill::SkillData, unit::GodUnit}, mess::Mess};
use unity::prelude::*;

#[unity::class("App", "RingListSkillMenu_SkillHelpWindow")]
pub struct SkillHelpWindow {}

#[unity::class("App", "RingListSkillMenu_MenuItem_Skill")]
pub struct SkillMenuSkill {
    junk: [u8;0x68],
    pub skill: &'static SkillData,
}

#[unity::class("App", "HelpParamSetter")]
pub struct HelpParamSetter {
    junk: [u8;0xf0],
    pub contentstext: &'static TextMeshProUGUI,
}

#[unity::class("App", "TMPro_TextMeshProUGUI")]
pub struct TextMeshProUGUI {
    pub parent: TMPText,

}

#[unity::class("App", "TMPro_TMP_Text")]
pub struct TMPText {
    parent: [u8;0xc8],
    pub text: &'static Il2CppString,
}

#[unity::hook("App", "SkillData", "GetHelp")]
pub fn get_help(this: &SkillData, method_info: OptionalMethod) -> &'static Il2CppString {
    let msid = this.help;
    if let Some(msid) = msid {
        let help = Mess::get(msid);
        println!("{}", help.to_string());
        let mut help_str = help.to_string();
        let s_index = help_str.find("【M");
        if let Some(s_index) = s_index {
            let s_index = s_index+3;
            println!("s_index: {}, help_str: {}", s_index, help_str.len());
            let mut msid_str = help_str.split_off(s_index);
            let e_index = msid_str.find("】");
            if let Some(e_index) = e_index {
                let e_str = msid_str.split_off(e_index);

                let skill_name = Mess::get(msid_str.clone());
                let msidh = msid_str.replace("_", "_H_");
                let skill_help = Mess::get(msidh);
                
                let new_help =  help_str 
                + skill_name.to_string().as_str() 
                + e_str.as_str() 
                + "\n\n【" 
                + skill_name.to_string().as_str()
                + "】\n"
                + skill_help.to_string().as_str();

                return Il2CppString::new(new_help);
            }
        }   
        help
    } else {
        call_original!(this, method_info)
    }
}

#[skyline::hook(offset = 0x01d5e3f0)]
pub fn skillhelpwindow_setdata(this: &SkillHelpWindow, menuitem: &SkillMenuSkill, method_info: OptionalMethod) {
    println!("Test: HelpWindow");
    call_original!(this, menuitem, method_info)
}

#[unity::hook("App", "HelpParamSetter", "SetSkill")]
pub fn help_setskill(this: &HelpParamSetter, frame: u64, skill: &SkillData, bengage: bool, god: &GodUnit, method_info: OptionalMethod) {
    call_original!(this, frame, skill, bengage, god, method_info);
    let new_text = get_help(skill, None);
    trysettext(this.contentstext, new_text);
}

#[unity::from_offset("App", "InfoUtil", "TrySetText")]
pub fn infoutil_trysettext(tmp: &TextMeshProUGUI, str: &'static Il2CppString, method_info: OptionalMethod);

pub fn trysettext(tmp: &TextMeshProUGUI, str: &'static Il2CppString) {
    unsafe {
        infoutil_trysettext(tmp, str, None);
    }
}

#[skyline::main(name = "keywords")]
pub fn main() {
    std::panic::set_hook(Box::new(|info| {
        let location = info.location().unwrap();
        let msg = match info.payload().downcast_ref::<&'static str>() {
            Some(s) => *s,
            None => {
                match info.payload().downcast_ref::<String>() {
                    Some(s) => &s[..],
                    None => "Box<Any>",
                }
            },
        };

        let err_msg = format!(
            "Skill Keywords plugin has panicked at '{}' with the following message:\n{}\0",
            location,
            msg
        );

        skyline::error::show_error(
            42069,
            "Skill Keywords plugin has panicked! Please open the details and send a screenshot to the developer, then close the game.\n\0",
            err_msg.as_str(),
        );
    }));

    skyline::install_hooks!(get_help, skillhelpwindow_setdata, help_setskill);
}
