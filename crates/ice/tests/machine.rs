//! What the small Linux answers.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use kubatlas_ice::{Linux, Note, State};

fn machine(lines: &[&str]) -> Linux {
    Linux::begin(lines.iter().copied()).expect("a machine")
}

fn out(linux: &mut Linux, line: &str) -> String {
    let said = linux.run(line);
    assert!(said.ok, "{line}: {:?}", said.lines);
    said.lines.join("\n")
}

#[test]
fn folders_and_files() {
    let mut l = machine(&[]);
    out(&mut l, "mkdir -p shop/orders && cd shop");
    assert_eq!(out(&mut l, "pwd"), "/home/anna/shop");
    out(
        &mut l,
        "echo one > a.txt; echo two >> a.txt; cp a.txt orders/; mv a.txt b.txt",
    );
    assert_eq!(out(&mut l, "cat orders/a.txt b.txt | wc -l"), "4");
    assert_eq!(out(&mut l, "ls *.txt"), "b.txt");
    assert!(!l.run("rm orders").ok);
    out(&mut l, "rm -r orders");
    assert_eq!(out(&mut l, "ls"), "b.txt");
    out(&mut l, "cd ..");
    assert_eq!(out(&mut l, "cd -"), "/home/anna/shop");
    assert!(!l.run("mkdir x/y").ok);
    out(&mut l, "echo gone > b.txt");
    assert_eq!(out(&mut l, "cat b.txt"), "gone");
}

#[test]
fn pipes_count_and_sort() {
    let mut l =
        machine(&[r"@file log.txt GET /a 200\nGET /b 500\nGET /a 200\nGET /c 500\nGET /a 500"]);
    let top = "cut -d ' ' -f 2 log.txt | sort | uniq -c | sort -rn | head -1";
    assert_eq!(out(&mut l, top).trim(), "3 /a");
    assert_eq!(out(&mut l, "grep -c 500$ log.txt"), "3");
    assert_eq!(out(&mut l, "grep -n '/b' log.txt"), "2:GET /b 500");
    assert_eq!(
        out(&mut l, "cat log.txt | tr A-Z a-z | tail -n 1"),
        "get /a 500"
    );
    assert!(!l.run("grep nothing log.txt").ok);
    out(&mut l, "sort log.txt > log.txt");
    assert_eq!(l.run("cat log.txt").lines.len(), 0);
}

#[test]
fn mistakes_go_where_the_arrows_say() {
    let mut l = machine(&[]);
    l.run("ls nothing 2> err.txt");
    assert!(out(&mut l, "cat err.txt").contains("No such file"));
    l.run("ls nothing > all.txt 2>&1");
    assert!(out(&mut l, "cat all.txt").contains("No such file"));
    // The other way round the mistake still goes to the screen.
    assert_eq!(l.run("ls nothing 2>&1 > all.txt").lines.len(), 1);
}

#[test]
fn rights_are_kept() {
    let mut l = machine(&[
        "@file /etc/shop.conf port=80",
        "sudo chmod 600 /etc/shop.conf",
    ]);
    let said = l.run("cat /etc/shop.conf");
    assert_eq!(said.note, Some(Note::Denied("/etc/shop.conf".into(), 4)));
    assert_eq!(out(&mut l, "sudo cat /etc/shop.conf"), "port=80");
    // The arrow is opened by me, not by root.
    assert!(!l.run("sudo echo port=90 > /etc/shop.conf").ok);
    out(&mut l, "echo port=90 | sudo tee /etc/shop.conf");
    out(
        &mut l,
        "sudo groupadd web && sudo usermod -aG web anna && sudo chown root:web /etc/shop.conf",
    );
    out(&mut l, "sudo chmod g+r /etc/shop.conf");
    assert_eq!(out(&mut l, "cat /etc/shop.conf"), "port=90");
    assert!(out(&mut l, "ls -l /etc/shop.conf").starts_with("-rw-r----- root   web"));
    // A shut folder shuts what is in it, and a file goes if the folder allows it.
    out(
        &mut l,
        "mkdir room; echo x > room/a; chmod 000 room/a; chmod u-x room",
    );
    assert!(!l.run("cat room/a").ok);
    out(&mut l, "chmod 755 room; rm room/a");
}

#[test]
fn links_lead_on() {
    let mut l = machine(&["mkdir v1 v2", "echo one > v1/page", "echo two > v2/page"]);
    out(&mut l, "ln -s v1 current");
    assert_eq!(out(&mut l, "cat current/page"), "one");
    out(&mut l, "ln -sfn v2 current");
    assert_eq!(out(&mut l, "cat current/page"), "two");
    out(&mut l, "rm -r v2");
    assert!(!l.run("cat current/page").ok);
}

#[test]
fn a_deleted_file_that_is_held_keeps_its_room() {
    let mut l = machine(&[
        "@disk 10G",
        "@file /var/log/app.log x",
        "@big /var/log/app.log 9G",
        "@process app anna 3 holds=/var/log/app.log",
    ]);
    assert!(out(&mut l, "df -h").contains(" 91% /"));
    out(&mut l, "sudo rm /var/log/app.log");
    assert!(out(&mut l, "df -h").contains(" 90% /") || out(&mut l, "df -h").contains(" 91% /"));
    out(&mut l, "pkill app");
    assert!(l.taken() < 1000);
}

#[test]
fn processes_and_services() {
    let mut l = machine(&[
        "@process mill anna 97 stubborn",
        "@file /usr/bin/shop program",
        "sudo chmod +x /usr/bin/shop",
        r"@file /etc/systemd/system/shop.service [Service]\nExecStart=/usr/bin/shop --port 80\nRestart=always\n[Install]\nWantedBy=multi-user.target",
    ]);
    let pid = l.processes[0].pid;
    assert_eq!(
        l.run(&format!("kill {pid}")).note,
        Some(Note::Stubborn("mill".into()))
    );
    out(&mut l, &format!("kill -STOP {pid}"));
    assert_eq!(l.processes[0].state, State::Stopped);
    out(&mut l, &format!("kill -9 {pid}"));
    assert!(l.processes.is_empty());
    assert_eq!(l.run("systemctl start shop").note, Some(Note::NeedsRoot));
    out(&mut l, "sudo systemctl enable --now shop");
    assert_eq!(out(&mut l, "systemctl is-active shop"), "active");
    assert_eq!(
        l.run("sudo pkill shop").note,
        Some(Note::Again("shop".into()))
    );
    out(
        &mut l,
        "sudo sed -i 's/port 80/port 81/' /etc/systemd/system/shop.service",
    );
    assert_eq!(
        l.run("sudo systemctl restart shop").note,
        Some(Note::NotRead("shop".into()))
    );
    out(
        &mut l,
        "sudo systemctl daemon-reload && sudo systemctl restart shop",
    );
    assert!(out(&mut l, "sudo ss -ltnp").contains(":81 shop"));
}

#[test]
fn find_and_tar() {
    let mut l = machine(&[
        "mkdir -p a/b",
        "@file a/b/old.log x",
        "@age a/b/old.log 40",
        "@file a/new.log y",
    ]);
    assert_eq!(
        out(&mut l, "find a -name '*.log' -mtime +30"),
        "a/b/old.log"
    );
    out(
        &mut l,
        "tar -czf a.tar.gz a && rm -r a && tar -xzf a.tar.gz",
    );
    assert_eq!(out(&mut l, "cat a/b/old.log"), "x");
    out(&mut l, "find . -name '*.log' -delete");
    assert_eq!(out(&mut l, "find a -type f"), "");
}
