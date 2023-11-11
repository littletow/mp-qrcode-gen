#![windows_subsystem = "windows"]

extern crate native_windows_derive as nwd;
extern crate native_windows_gui as nwg;

use nwd::NwgUi;
use nwg::NativeUi;

#[derive(Default, NwgUi)]
pub struct MainApp {
    #[nwg_control(size: (400, 500), position: (300, 300), title: "小工具-生成小程序码", flags: "WINDOW|VISIBLE")]
    #[nwg_events( OnWindowClose: [MainApp::exit],OnInit:[MainApp::load_data] )]
    window: nwg::Window,

    #[nwg_resource]
    decoder: nwg::ImageDecoder,

    #[nwg_resource(family: "Arial", size: 16)]
    arial16: nwg::Font,

    #[nwg_resource(family: "Arial", size: 14)]
    arial14: nwg::Font,

    #[nwg_layout(parent: window)]
    layout: nwg::GridLayout,

    #[nwg_control()]
    #[nwg_layout_item(layout: layout, col: 0, row: 0, col_span: 4, row_span: 2)]
    img_gzh: nwg::ImageFrame,

    #[nwg_control()]
    #[nwg_layout_item(layout: layout, col: 4, row: 0, col_span: 2, row_span: 2)]
    img_wander: nwg::ImageFrame,

    #[nwg_control(text: "请输入APPID：", font: Some(&data.arial16))]
    #[nwg_layout_item(layout: layout, col: 0,col_span:6, row: 2)]
    lbl_appid: nwg::Label,

    #[nwg_control(text: "", size: (280, 35), position: (10, 10), focus: true)]
    #[nwg_layout_item(layout: layout, col: 0,col_span:6, row: 3)]
    edt_appid: nwg::TextInput,

    #[nwg_control(text: "请输入APPSECRET：", font: Some(&data.arial16))]
    #[nwg_layout_item(layout: layout, col: 0,col_span:6, row: 4)]
    lbl_appsecret: nwg::Label,

    #[nwg_control(text: "", size: (280, 35), position: (10, 10))]
    #[nwg_layout_item(layout: layout, col: 0,col_span:6, row: 5)]
    edt_appsecret: nwg::TextInput,

    #[nwg_control(text: "请输入页面路径：", font: Some(&data.arial16))]
    #[nwg_layout_item(layout: layout, col: 0,col_span:6, row: 6)]
    lbl_page: nwg::Label,

    #[nwg_control(text: "", size: (280, 35), position: (10, 10))]
    #[nwg_layout_item(layout: layout, col: 0,col_span:6, row: 7)]
    edt_page: nwg::TextInput,

    #[nwg_control(text: "获取TOKEN", size: (280, 70), position: (10, 50))]
    #[nwg_layout_item(layout: layout, col: 0,col_span:2, row: 8)]
    #[nwg_events( OnButtonClick: [MainApp::get_token] )]
    btn_gettoken: nwg::Button,

    #[nwg_control(text: "长接口1", size: (280, 70), position: (10, 50), enabled:false)]
    #[nwg_layout_item(layout: layout, col: 2,col_span:2, row: 8)]
    #[nwg_events( OnButtonClick: [MainApp::get_qrcode1] )]
    btn_qrcode1: nwg::Button,

    #[nwg_control(text: "长接口2", size: (280, 70), position: (10, 50), enabled:false)]
    #[nwg_layout_item(layout: layout, col: 4,col_span:2, row: 8)]
    #[nwg_events( OnButtonClick: [MainApp::get_qrcode2] )]
    btn_qrcode2: nwg::Button,

    #[nwg_control(text: "使用说明，请先获取token，然后再生成小程序码，\n生成的小程序码存放在output目录下。", font: Some(&data.arial14))]
    #[nwg_layout_item(layout: layout, col: 0,col_span:6, row: 9,row_span: 1)]
    lbl_desc: nwg::Label,
}

impl MainApp {
    fn load_data(&self) {
        let gimg = &self.img_gzh;
        println!("1-{:?}", gimg.size());
        let filedata = self.decoder.from_filename("./images/url.png").unwrap();
        let framedata = filedata.frame(0).unwrap();
        let ndata = self.decoder.resize_image(&framedata, [88, 88]).unwrap();
        let nbm = ndata.as_bitmap().unwrap();
        gimg.set_bitmap(Some(&nbm));

        let wimg = &self.img_wander;
        println!("1-{:?}", wimg.size());
        let wdata = self.decoder.from_filename("./images/url.png").unwrap();
        let wframedata = wdata.frame(0).unwrap();
        let wndata = self.decoder.resize_image(&wframedata, [88, 88]).unwrap();
        let wnbm = wndata.as_bitmap().unwrap();
        wimg.set_bitmap(Some(&wnbm));
    }

    fn get_token(&self) {
        let appid = self.edt_appid.text();
        if appid == "" {
            nwg::modal_error_message(&self.window, "提示", "APPID为空");
            return;
        }
        let appsecret = self.edt_appsecret.text();
        if appsecret == "" {
            nwg::modal_error_message(&self.window, "提示", "APPSECERT为空");
            return;
        }
        self.btn_gettoken.set_enabled(false);
        self.btn_qrcode1.set_enabled(true);
        self.btn_qrcode2.set_enabled(true);
        nwg::modal_info_message(&self.window, "提示", "获取成功");
    }

    fn get_qrcode1(&self) {
        let page = self.edt_page.text();
        if page == "" {
            nwg::modal_error_message(&self.window, "提示", "页面路径为空");
            return;
        }
        nwg::modal_info_message(&self.window, "提示", "生成成功");
    }

    fn get_qrcode2(&self) {
        let page = self.edt_page.text();
        if page == "" {
            nwg::modal_error_message(&self.window, "提示", "页面路径为空");
            return;
        }
        nwg::modal_info_message(&self.window, "提示", "生成成功");
    }

    fn exit(&self) {
        nwg::stop_thread_dispatch();
    }
}

fn main() {
    nwg::init().expect("Failed to init Native Windows GUI");
    nwg::Font::set_global_family("Segoe UI").expect("Failed to set default font");

    let _app = MainApp::build_ui(Default::default()).expect("Failed to build UI");

    nwg::dispatch_thread_events();
}
