//! Editors, disks, packages, timers, cron, names, keys and scripts.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use kubatlas_ice::{Linux, Note};

fn machine(lines: &[&str]) -> Linux {
    Linux::begin(lines.iter().copied()).expect("a machine")
}

fn out(linux: &mut Linux, line: &str) -> String {
    let said = linux.run(line);
    assert!(said.ok, "{line}: {:?}", said.lines);
    said.lines.join("\n")
}

#[test]
fn vim_opens_and_lets_go() {
    let mut l = machine(&["@file shop.conf port=80\\nhost=a"]);
    out(&mut l, "vim shop.conf");
    out(&mut l, "dd");
    let said = l.run(":q");
    assert!(!said.ok && said.note == Some(Note::Unsaved));
    out(&mut l, ":q!");
    assert_eq!(out(&mut l, "cat shop.conf"), "port=80\nhost=a");
    for key in ["vi shop.conf", "o", "debug=off", "Esc", ":%s/80/81/", ":wq"] {
        out(&mut l, key);
    }
    assert_eq!(out(&mut l, "cat shop.conf"), "port=81\ndebug=off\nhost=a");
    for key in ["vim shop.conf", "i", ":wq"] {
        out(&mut l, key);
    }
    // Whoever forgets Esc writes it into the file.
    assert!(l.editor.is_some());
    for key in ["Esc", "dd", "u", ":q!"] {
        out(&mut l, key);
    }
    for key in ["nano new.txt", "hello", "^X", "Y"] {
        out(&mut l, key);
    }
    assert_eq!(out(&mut l, "cat new.txt"), "hello");
}

#[test]
fn a_disk_covers_what_was_there() {
    let mut l = machine(&[
        "@store /dev/sdb1 500G",
        "sudo mkdir /mnt",
        "@file /mnt/old.txt x",
        "@file /etc/fstab # what where",
    ]);
    assert_eq!(
        l.run("sudo mount /dev/sdb1 /mnt").note,
        Some(Note::NoShelves("sdb1".into()))
    );
    out(&mut l, "sudo mkfs.ext4 /dev/sdb1");
    assert!(!l.run("mount /dev/sdb1 /mnt").ok);
    out(&mut l, "sudo mount /dev/sdb1 /mnt");
    assert_eq!(out(&mut l, "ls /mnt"), "");
    out(&mut l, "echo new | sudo tee /mnt/new.txt");
    assert!(out(&mut l, "df -h").contains("/mnt"));
    assert!(!l.run("sudo rm -r /mnt").ok);
    out(&mut l, "cd /mnt");
    assert!(matches!(
        l.run("sudo umount /mnt").note,
        Some(Note::Busy(_))
    ));
    out(&mut l, "cd ~ && sudo umount /mnt");
    assert_eq!(out(&mut l, "ls /mnt"), "old.txt");
    out(
        &mut l,
        "echo '/dev/sdb1 /mnt ext4 defaults,nofail 0 2' | sudo tee -a /etc/fstab",
    );
    out(&mut l, "sudo mount -a");
    assert_eq!(out(&mut l, "ls /mnt"), "new.txt");
}

#[test]
fn packages_come_and_go() {
    let mut l = machine(&[
        "@package nginx 1.24",
        "@packed nginx /usr/sbin/nginx program",
        "@packed nginx /etc/nginx/nginx.conf port 80;",
    ]);
    assert!(!l.run("sudo apt install nginx").ok);
    out(&mut l, "sudo apt update");
    assert!(out(&mut l, "apt-get -s install nginx").contains("Inst"));
    out(&mut l, "sudo apt install -y nginx");
    assert_eq!(
        out(&mut l, "dpkg -S /usr/sbin/nginx"),
        "nginx: /usr/sbin/nginx"
    );
    l.meanwhile(["@newer nginx 1.26"]).unwrap();
    assert!(!out(&mut l, "sudo apt upgrade").contains("Setting"));
    out(&mut l, "sudo apt update && sudo apt upgrade");
    assert!(out(&mut l, "dpkg -l nginx").contains("1.26"));
    out(&mut l, "sudo apt remove nginx");
    assert_eq!(out(&mut l, "ls /etc/nginx"), "nginx.conf");
    out(&mut l, "sudo apt purge nginx");
    assert!(!l.run("ls /etc/nginx").ok);
}

const COUNT: &str = "@file /usr/bin/count #!/bin/bash\\necho counted";

#[test]
fn the_night_does_its_work() {
    let u = "/etc/systemd/system/count";
    let mut l = machine(&[
        COUNT,
        "sudo chmod 755 /usr/bin/count",
        &format!("@file {u}.service [Service]\\nType=oneshot\\nExecStart=/usr/bin/count"),
        &format!(
            "@file {u}.timer [Timer]\\nOnCalendar=*-*-* 03:00:00\\n[Install]\\nWantedBy=timers.target"
        ),
    ]);
    out(&mut l, "sudo systemctl start count");
    assert!(out(&mut l, "journalctl -u count").contains("count: counted"));
    assert!(!l.run("sudo systemctl enable count").ok);
    out(&mut l, "sudo systemctl enable --now count.timer");
    assert!(out(&mut l, "systemctl list-timers").contains("03:00:00 count.timer"));
    l.meanwhile(["@night"]).unwrap();
    assert_eq!(out(&mut l, "journalctl -u count | grep -c counted"), "2");

    out(
        &mut l,
        "echo '30 2 * * * count >> /home/anna/n.log' > my.cron",
    );
    out(&mut l, "crontab my.cron");
    l.meanwhile(["@night"]).unwrap();
    assert_eq!(out(&mut l, "cat n.log"), "counted");
    out(&mut l, "echo 'every night count' > bad.cron");
    assert!(!l.run("crontab bad.cron").ok);
    out(&mut l, "crontab -r");
    assert!(!l.run("crontab -l").ok);
}

#[test]
fn logs_go_round() {
    let mut l = machine(&[
        "@file shop.log one",
        "@file rule.conf /home/anna/shop.log {\\n  rotate 2\\n  create\\n}",
    ]);
    assert!(out(&mut l, "logrotate -d rule.conf").contains("renaming"));
    for word in ["two", "three", "four"] {
        out(&mut l, "/usr/sbin/logrotate -f rule.conf");
        out(&mut l, &format!("echo {word} > shop.log"));
    }
    assert_eq!(
        out(&mut l, "cat shop.log shop.log.1 shop.log.2"),
        "four\nthree\ntwo"
    );
    assert!(!l.run("ls shop.log.3").ok);
}

#[test]
fn names_and_keys_lead_to_others() {
    let mut l = machine(&[
        "@page 10.0.0.9 the new shop",
        "@dns shop.example 10.0.0.9",
        "@machine 10.0.0.5 shop",
        "@on 10.0.0.5 @file menu.txt soup",
        "@file /etc/hosts 127.0.0.1 localhost",
    ]);
    assert_eq!(out(&mut l, "curl -s http://shop.example"), "the new shop");
    out(
        &mut l,
        "echo '10.0.0.8 shop.example' | sudo tee -a /etc/hosts",
    );
    assert!(out(&mut l, "getent hosts shop.example").starts_with("10.0.0.8"));
    assert_eq!(out(&mut l, "dig +short shop.example"), "10.0.0.9");
    assert!(!l.run("curl http://shop.example").ok);
    let line = "curl --resolve shop.example:80:10.0.0.9 http://shop.example";
    assert_eq!(out(&mut l, line), "the new shop");

    assert!(matches!(
        l.run("ssh anna@10.0.0.5").note,
        Some(Note::NoKey(_))
    ));
    out(&mut l, "ssh-keygen -t ed25519 -N \"\"");
    out(&mut l, "ssh-copy-id anna@10.0.0.5");
    assert_eq!(out(&mut l, "ssh anna@10.0.0.5 cat menu.txt"), "soup");
    out(&mut l, "chmod 644 .ssh/id_ed25519");
    assert!(matches!(
        l.run("ssh anna@10.0.0.5").note,
        Some(Note::OpenKey(_))
    ));
    out(&mut l, "chmod 600 .ssh/id_ed25519");
    out(
        &mut l,
        "echo 'Host shop' > .ssh/config; echo '  HostName 10.0.0.5' >> .ssh/config",
    );
    out(&mut l, "echo tea > tea.txt; scp tea.txt shop:");
    out(&mut l, "ssh shop");
    assert_eq!(out(&mut l, "hostname"), "shop");
    assert_eq!(out(&mut l, "ls"), "menu.txt  tea.txt");
    out(&mut l, "sudo su -; exit");
    assert_eq!(l.host, "shop");
    out(&mut l, "exit");
    assert_eq!(out(&mut l, "ls tea.txt"), "tea.txt");
    assert!(l.host.is_empty() && !l.run("ls menu.txt").ok);
}

#[test]
fn a_script_leaves_a_number() {
    let mut l = machine(&[
        "@file bad.sh #!/bin/bash\\ncp -r shop backup\\necho done",
        "@file three.sh #!/bin/bash\\necho \"hello $1\"\\nexit 3",
    ]);
    let said = l.run("./bad.sh");
    assert_eq!(
        (said.ok, l.run("echo $?").lines[0].as_str()),
        (false, "126")
    );
    out(&mut l, "chmod +x bad.sh three.sh");
    assert!(out(&mut l, "./bad.sh").ends_with("done"));
    assert!(!l.run("bash -e bad.sh").ok);
    out(&mut l, "sed -i '1a set -euo pipefail' bad.sh");
    assert!(!l.run("./bad.sh").ok);
    out(&mut l, "mkdir shop && ./bad.sh");
    assert_eq!(l.run("./three.sh Anna").lines, ["hello Anna"]);
    assert_eq!(out(&mut l, "echo \"code $?\""), "code 3");
    assert_eq!(out(&mut l, "NAME=shop; echo $NAME '$NAME'"), "shop $NAME");
}
