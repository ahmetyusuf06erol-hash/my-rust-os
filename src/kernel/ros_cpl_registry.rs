#![allow(dead_code)]
#[derive(Copy, Clone)]
pub struct CplApplet {
    pub cpl_file: &'static str,
    pub title: &'static str,
    pub target_win: usize,
}

pub const ROS_CPL_APPLETS: [CplApplet; 6] = [
    CplApplet {
        cpl_file: "desk.cpl",
        title: "Display",
        target_win: 0,
    },
    CplApplet {
        cpl_file: "sysdm.cpl",
        title: "System",
        target_win: 1,
    },
    CplApplet {
        cpl_file: "hdwwiz.cpl",
        title: "Add Hardware",
        target_win: 2,
    },
    CplApplet {
        cpl_file: "mmsys.cpl",
        title: "Sound",
        target_win: 3,
    },
    CplApplet {
        cpl_file: "ncpa.cpl",
        title: "Network Connections",
        target_win: 4,
    },
    CplApplet {
        cpl_file: "appwiz.cpl",
        title: "Programs",
        target_win: 5,
    },
];

pub fn find_cpl(name: &str) -> Option<&'static CplApplet> {
    for applet in &ROS_CPL_APPLETS {
        if applet.cpl_file == name {
            return Some(applet);
        }
    }
    None
}
