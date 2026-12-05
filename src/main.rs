use adw::prelude::*;
use adw::{gio, glib, gtk};
use std::cell::{Cell, RefCell};
use std::ffi::OsStr;
use std::net::Ipv4Addr;
use std::path::PathBuf;
use std::rc::Rc;

const LOGIN_PREFIX: &str = "https://login.tailscale.com/a/";

#[derive(Debug, PartialEq, Eq)]
enum SessionLine<'a> {
    Connected(Ipv4Addr),
    SignIn(&'a str),
    Detail(&'a str),
    Ignore,
}

fn parse_line(line: &str) -> SessionLine<'_> {
    let line = line.trim();
    if let Some(token) = line.strip_prefix(LOGIN_PREFIX) {
        return if !token.is_empty()
            && token
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
        {
            SessionLine::SignIn(line)
        } else {
            SessionLine::Ignore
        };
    }
    if let Some(Ok(ip)) = line.strip_prefix("TS_CONNECTED=").map(str::parse) {
        return SessionLine::Connected(ip);
    }
    if line.is_empty() {
        SessionLine::Ignore
    } else {
        SessionLine::Detail(line)
    }
}

struct Ui {
    launcher: PathBuf,
    window: glib::WeakRef<adw::ApplicationWindow>,
    status: adw::StatusPage,
    address: gtk::Label,
    connection_switch: adw::SwitchRow,
    sign_in: gtk::LinkButton,
    details: gtk::TextBuffer,
    process: RefCell<Option<gio::Subprocess>>,
    stopping: Cell<bool>,
    closing: Cell<bool>,
}

impl Ui {
    fn start(self: &Rc<Self>) {
        self.details.set_text("");
        let launcher = gio::SubprocessLauncher::new(
            gio::SubprocessFlags::STDOUT_PIPE | gio::SubprocessFlags::STDERR_MERGE,
        );
        let process =
            match launcher.spawn(&[self.launcher.as_os_str(), OsStr::new("--gui-session")]) {
                Ok(process) => process,
                Err(error) => {
                    self.status.set_title("Käynnistys epäonnistui");
                    self.detail(error.message());
                    self.connection_switch.set_active(false);
                    return;
                }
            };
        let output = gio::DataInputStream::new(&process.stdout_pipe().expect("stdout pipe"));
        self.process.replace(Some(process.clone()));
        self.stopping.set(false);
        self.status.set_title("Yhdistetään…");

        let ui = Rc::clone(self);
        glib::spawn_future_local(async move {
            loop {
                match output.read_line_utf8_future(glib::Priority::DEFAULT).await {
                    Ok(Some(line)) => ui.handle_line(line.as_str()),
                    Ok(None) => break,
                    Err(error) => {
                        ui.detail(error.message());
                        process.send_signal(libc::SIGTERM);
                        break;
                    }
                }
            }
            let success = match process.wait_future().await {
                Ok(()) => process.is_successful(),
                Err(error) => {
                    ui.detail(error.message());
                    false
                }
            };
            ui.finish(success);
        });
    }

    fn handle_line(&self, line: &str) {
        match parse_line(line) {
            SessionLine::SignIn(uri) if !self.stopping.get() => {
                self.sign_in.set_uri(uri);
                self.sign_in.set_visited(false);
                self.sign_in.set_visible(true);
                self.status.set_title("Kirjaudu selaimessa");
            }
            SessionLine::Connected(ip) if !self.stopping.get() => {
                self.hide_sign_in();
                self.status.set_title("Yhdistetty");
                self.address.set_label(&ip.to_string());
                self.address.set_visible(true);
            }
            SessionLine::Detail(line) => self.detail(line),
            _ => (),
        }
    }

    fn detail(&self, line: &str) {
        self.details.insert(&mut self.details.end_iter(), line);
        self.details.insert(&mut self.details.end_iter(), "\n");
        let extra = self.details.line_count() - 200;
        if extra > 0 {
            if let Some(mut end) = self.details.iter_at_line(extra) {
                self.details
                    .delete(&mut self.details.start_iter(), &mut end);
            }
        }
    }

    fn hide_sign_in(&self) {
        self.sign_in.set_visible(false);
        self.sign_in.set_uri("https://login.tailscale.com/");
    }

    fn stop(&self) {
        if let Some(process) = self.process.borrow().as_ref() {
            if !self.stopping.replace(true) {
                self.status.set_title("Katkaistaan yhteys…");
                self.connection_switch.set_sensitive(false);
                self.hide_sign_in();
                self.address.set_visible(false);
                process.send_signal(libc::SIGTERM);
            }
        }
    }

    fn finish(&self, success: bool) {
        self.process.replace(None);
        if self.closing.get() {
            if let Some(window) = self.window.upgrade() {
                window.close();
            }
            return;
        }
        self.hide_sign_in();
        self.address.set_visible(false);
        self.status
            .set_title(if self.stopping.replace(false) || success {
                "Ei yhteyttä"
            } else {
                "Yhteys epäonnistui"
            });
        self.connection_switch.set_active(false);
        self.connection_switch.set_sensitive(true);
    }
}

fn build_window(app: &adw::Application, launcher: PathBuf) {
    let window = adw::ApplicationWindow::builder()
        .application(app)
        .title("Toggle Tailscale")
        .default_width(480)
        .default_height(640)
        .build();
    let toolbar = adw::ToolbarView::new();
    toolbar.add_top_bar(&adw::HeaderBar::new());
    window.set_content(Some(&toolbar));

    let status = adw::StatusPage::builder()
        .title("Ei yhteyttä")
        .icon_name("network-vpn-symbolic")
        .build();
    toolbar.set_content(Some(&status));

    let controls = gtk::Box::new(gtk::Orientation::Vertical, 12);
    status.set_child(Some(&controls));
    let address = gtk::Label::builder()
        .selectable(true)
        .visible(false)
        .build();
    controls.append(&address);
    let connection_switch = adw::SwitchRow::builder().title("Tailscale-yhteys").build();
    let connection_list = gtk::ListBox::builder()
        .selection_mode(gtk::SelectionMode::None)
        .css_classes(["boxed-list"])
        .build();
    connection_list.append(&connection_switch);
    controls.append(&connection_list);
    let sign_in = gtk::LinkButton::builder()
        .label("Avaa kirjautumissivu")
        .visible(false)
        .halign(gtk::Align::Center)
        .build();
    controls.append(&sign_in);

    let details = gtk::TextBuffer::new(None);
    let log_view = gtk::TextView::builder()
        .buffer(&details)
        .editable(false)
        .cursor_visible(false)
        .monospace(true)
        .wrap_mode(gtk::WrapMode::WordChar)
        .left_margin(8)
        .right_margin(8)
        .build();
    let scroll = gtk::ScrolledWindow::builder()
        .child(&log_view)
        .min_content_height(110)
        .build();
    let expander = gtk::Expander::builder()
        .label("Lisätiedot")
        .child(&scroll)
        .build();
    controls.append(&expander);

    let ui = Rc::new(Ui {
        launcher,
        window: window.downgrade(),
        status,
        address,
        connection_switch: connection_switch.clone(),
        sign_in,
        details,
        process: RefCell::new(None),
        stopping: Cell::new(false),
        closing: Cell::new(false),
    });
    let weak = Rc::downgrade(&ui);
    connection_switch.connect_active_notify(move |row| {
        if let Some(ui) = weak.upgrade() {
            if !row.is_active() {
                ui.stop();
            } else if ui.process.borrow().is_none() {
                ui.start();
            }
        }
    });
    window.connect_close_request(move |_| {
        if ui.process.borrow().is_none() {
            return glib::Propagation::Proceed;
        }
        ui.closing.set(true);
        ui.stop();
        glib::Propagation::Stop
    });
    window.present();
}

fn main() -> glib::ExitCode {
    let Some(launcher) = std::env::args_os().nth(1) else {
        eprintln!("Käynnistä toggle-ts AppRun-komennolla.");
        return glib::ExitCode::FAILURE;
    };
    if adw::init().is_err() {
        eprintln!("Graafinen näyttö ei ole käytettävissä. Käytä valitsinta --cli.");
        return glib::ExitCode::FAILURE;
    }
    let launcher = PathBuf::from(launcher);
    let app = adw::Application::builder()
        .application_id("local.toggle_ts.ToggleTs")
        .flags(gio::ApplicationFlags::NON_UNIQUE)
        .build();
    app.connect_activate(move |app| {
        if let Some(window) = app.active_window() {
            window.present();
        } else {
            build_window(app, launcher.clone());
        }
    });
    app.run_with_args(&["toggle-ts"])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_only_ipv4_connection_markers() {
        assert_eq!(
            parse_line("TS_CONNECTED=100.64.0.1"),
            SessionLine::Connected(Ipv4Addr::new(100, 64, 0, 1))
        );
        assert_eq!(
            parse_line("TS_CONNECTED=::1"),
            SessionLine::Detail("TS_CONNECTED=::1")
        );
    }

    #[test]
    fn only_tailscale_login_tokens_become_links() {
        assert_eq!(
            parse_line("\thttps://login.tailscale.com/a/Abc_123 \r\n"),
            SessionLine::SignIn("https://login.tailscale.com/a/Abc_123")
        );
        assert!(matches!(
            parse_line("https://login.tailscale.com.example/a/token"),
            SessionLine::Detail(_)
        ));
        assert_eq!(
            parse_line("https://login.tailscale.com/a/a/b"),
            SessionLine::Ignore
        );
        assert_eq!(parse_line("   "), SessionLine::Ignore);
    }
}
