use std::path::PathBuf;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Place {
    pub process: String,
    pub class: String,
    pub bundle: String,
}

const EXPLORER: &str = "explorer";

const DESKTOP_AND_FOLDERS: [&str; 4] = ["Progman", "WorkerW", "CabinetWClass", "ExploreWClass"];

const FILE_MANAGERS: [&str; 16] = [
    "dopus",
    "doublecmd",
    "explorer++",
    "files",
    "fpilot",
    "freecommander",
    "multicommander",
    "onecommander",
    "q-dir",
    "q-dir_x64",
    "te32",
    "te64",
    "totalcmd",
    "totalcmd64",
    "xyplorer",
    "xyplorerfree",
];

const CHATS: [&str; 34] = [
    "64gram",
    "ayugram",
    "beeper",
    "ciscocollabhost",
    "dingtalk",
    "discord",
    "discordcanary",
    "discordptb",
    "element",
    "feishu",
    "ferdium",
    "franz",
    "kakaotalk",
    "lark",
    "line",
    "materialgram",
    "mattermost",
    "ms-teams",
    "qq",
    "rambox",
    "rocket.chat",
    "session",
    "signal",
    "slack",
    "teams",
    "telegram",
    "vesktop",
    "viber",
    "wechat",
    "weixin",
    "whatsapp",
    "whatsapp.root",
    "wire",
    "zulip",
];

const MAIL: [&str; 13] = [
    "betterbird",
    "emclientstore",
    "foxmail",
    "mailbird",
    "mailclient",
    "mailspring",
    "olk",
    "outlook",
    "proton mail",
    "spark desktop",
    "superhuman",
    "thunderbird",
    "tuta",
];

const BROWSERS: [&str; 14] = [
    "arc",
    "brave",
    "chrome",
    "chromium",
    "firefox",
    "floorp",
    "librewolf",
    "msedge",
    "mullvadbrowser",
    "opera",
    "thorium",
    "vivaldi",
    "waterfox",
    "zen",
];

const MAC_FILE_MANAGERS: [&str; 12] = [
    "com.apple.finder",
    "com.asiafu.Bloom",
    "com.binarynights.ForkLift",
    "com.binarynights.ForkLift-4",
    "com.cocoatech.PathFinder",
    "com.eltima.cmd1",
    "com.eltima.cmd1.mas",
    "com.eltima.cmd1.pro.mas",
    "com.jinghaoshe.qspace.pro",
    "com.panic.Transmit",
    "info.filesmanager.Files",
    "org.yanex.marta",
];

const MAC_CHATS: [&str; 34] = [
    "5ZSL2CJU2T.com.dingtalk.mac",
    "Cisco-Systems.Spark",
    "Mattermost.Desktop",
    "chat.rocket",
    "chat.simplex.app",
    "com.alibaba.DingTalkMac",
    "com.apple.MobileSMS",
    "com.automattic.beeper.desktop",
    "com.electron.lark",
    "com.ferdium.ferdium-app",
    "com.hnc.Discord",
    "com.hnc.DiscordCanary",
    "com.hnc.DiscordPTB",
    "com.kakao.KakaoTalkMac",
    "com.larksuite.larkApp",
    "com.loki-project.messenger-desktop",
    "com.meetfranz.franz",
    "com.microsoft.teams",
    "com.microsoft.teams2",
    "com.saenzramiro.rambox",
    "com.tdesktop.Telegram",
    "com.tencent.WeWorkMac",
    "com.tencent.qq",
    "com.tencent.xinWeChat",
    "com.tinyspeck.slackmacgap",
    "com.viber.osx",
    "dev.vencord.vesktop",
    "im.riot.app",
    "jp.naver.line.mac",
    "net.whatsapp.WhatsApp",
    "org.telegram.desktop",
    "org.whispersystems.signal-desktop",
    "org.zulip.zulip-electron",
    "ru.keepcoder.Telegram",
];

const MAC_MAIL: [&str; 19] = [
    "ch.protonmail.desktop",
    "com.apple.mail",
    "com.electron.shortwave",
    "com.emclient.mail.client",
    "com.freron.MailMate",
    "com.getmailbird.mailbird.appstore",
    "com.mailspring.mailspring",
    "com.microsoft.Outlook",
    "com.mimestream.Mimestream",
    "com.missiveapp.osx",
    "com.readdle.SparkDesktop",
    "com.readdle.SparkDesktop.appstore",
    "com.readdle.smartemail-Mac",
    "com.superhuman.electron",
    "com.superhuman.mail",
    "de.tutao.tutanota",
    "io.canarymail.mac",
    "it.bloop.airmail2",
    "org.mozilla.thunderbird",
];

const MAC_BROWSERS: [&str; 34] = [
    "ai.perplexity.comet",
    "app.zen-browser.zen",
    "com.apple.Safari",
    "com.apple.SafariTechnologyPreview",
    "com.brave.Browser",
    "com.brave.Browser.beta",
    "com.brave.Browser.nightly",
    "com.duckduckgo.macos.browser",
    "com.google.Chrome",
    "com.google.Chrome.beta",
    "com.google.Chrome.canary",
    "com.google.Chrome.dev",
    "com.kagi.kagimacOS",
    "com.microsoft.edgemac",
    "com.microsoft.edgemac.Beta",
    "com.microsoft.edgemac.Canary",
    "com.microsoft.edgemac.Dev",
    "com.operasoftware.Opera",
    "com.operasoftware.OperaGX",
    "com.vivaldi.Vivaldi",
    "company.thebrowser.Browser",
    "company.thebrowser.dia",
    "io.gitlab.librewolf-community.librewolf",
    "io.ungoogled-software.ungoogled-chromium",
    "net.imput.helium",
    "net.librewolf.librewolf",
    "net.mullvad.mullvadbrowser",
    "net.waterfox.waterfox",
    "org.chromium.Chromium",
    "org.mozilla.firefox",
    "org.mozilla.firefoxdeveloperedition",
    "org.mozilla.nightly",
    "org.torproject.torbrowser",
    "ru.yandex.desktop.yandex-browser",
];

pub fn takes_files(place: &Place) -> bool {
    if place.process.eq_ignore_ascii_case(EXPLORER) {
        return DESKTOP_AND_FOLDERS.contains(&place.class.as_str());
    }
    among(&[&FILE_MANAGERS, &CHATS, &MAIL, &BROWSERS], &place.process)
        || among(
            &[&MAC_FILE_MANAGERS, &MAC_CHATS, &MAC_MAIL, &MAC_BROWSERS],
            &place.bundle,
        )
}

fn among(lists: &[&[&str]], name: &str) -> bool {
    lists
        .iter()
        .flat_map(|list| list.iter())
        .any(|one| one.eq_ignore_ascii_case(name))
}

pub type Answer = Result<Option<PathBuf>, String>;

pub struct Answering<F: FnOnce(Answer)>(Option<F>);

impl<F: FnOnce(Answer)> Answering<F> {
    pub fn new(answered: F) -> Self {
        Self(Some(answered))
    }

    pub fn answer(mut self, answer: Answer) {
        self.tell(answer);
    }

    fn tell(&mut self, answer: Answer) {
        if let Some(answered) = self.0.take() {
            answered(answer);
        }
    }
}

impl<F: FnOnce(Answer)> Drop for Answering<F> {
    fn drop(&mut self) {
        self.tell(Err("the save window went away without an answer".into()));
    }
}

#[cfg(test)]
#[path = "places_test.rs"]
mod tests;
