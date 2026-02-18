use cursive::Cursive;
use cursive::views::{Dialog, TextView, Button, SelectView};
use cursive::event::Key;

fn main() {
    let mut siv = Cursive::default();

    // 启动画面
    let ascii_art = r#"
    ██████╗ ███████╗███████╗██╗     ██╗███╗   ██╗███████╗
    ██╔══██╗██╔════╝██╔════╝██║     ██║████╗  ██║██╔════╝
    ██║  ██║█████╗  █████╗  ██║     ██║██╔██╗ ██║█████╗  
    ██║  ██║██╔══╝  ██╔══╝  ██║     ██║██║╚██╗██║██╔══╝  
    ██████╔╝███████╗███████╗███████╗██║██║ ╚████║███████╗
    ╚═════╝ ╚══════╝╚══════╝╚══════╝╚═╝╚═╝  ╚═══╝╚══════╝
    
    ███╗   ███╗ ██████╗ ██████╗ ██╗██╗     ███████╗       
    ████╗ ████║██╔═══██╗██╔══██╗██║██║     ██╔════╝       
    ██╔████╔██║██║   ██║██████╔╝██║██║     █████╗         
    ██║╚██╔╝██║██║   ██║██╔══██╗██║██║     ██╔══╝         
    ██║ ╚═╝ ██║╚██████╔╝██████╔╝██║███████╗███████╗       
    ╚═╝     ╚═╝ ╚═════╝ ╚═════╝ ╚═╝╚══════╝╚══════╝       
    "#;

    siv.add_layer(
        Dialog::new()
            .title("AsciiWorld")
            .content(
                TextView::new(ascii_art)
            )
            .button("开始游戏", |s| {
                show_main_menu(s);
            })
            .button("退出", |s| {
                s.quit();
            })
    );

    // 设置按Esc退出
    siv.add_global_callback(Key::Esc, |s| {
        s.quit();
    });

    siv.run();
}

fn show_main_menu(s: &mut Cursive) {
    s.pop_layer();
    s.add_layer(
        Dialog::new()
            .title("主菜单")
            .content(
                SelectView::new()
                    .item("新的冒险")
                    .item("继续游戏")
                    .item("设置")
                    .item("关于")
                    .on_submit(|s, selection| {
                        match selection.as_str() {
                            "新的冒险" => {
                                s.pop_layer();
                                show_create_character(s);
                            }
                            "继续游戏" => {
                                s.add_layer(Dialog::info("暂无存档"));
                            }
                            "设置" => {
                                s.add_layer(Dialog::info("设置功能开发中..."));
                            }
                            "关于" => {
                                s.add_layer(Dialog::info("AsciiWorld v0.1.0\nASCII字符命令行RPG"));
                            }
                            _ => {}
                        }
                    })
            )
            .button("返回", |s| {
                s.pop_layer();
            })
    );
}

fn show_create_character(s: &mut Cursive) {
    s.add_layer(
        Dialog::new()
            .title("创建角色")
            .content(
                TextView::new("请输入角色名称:\n(开发中...)")
            )
            .button("返回", |s| {
                s.pop_layer();
            })
    );
}
