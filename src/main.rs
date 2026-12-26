fn main() {
  let msg = r#"
    WIP (work in progress)

    zh: 预计使用 instow 安装的软件包将使用以下的目录结构：
    en: The expected directory structure for the installed package is as follows:

    app_name/
      ├── .metadata.json
      ├── cache -> ~/.cache/app_name
      ├── config -> ~/.config/app_name
      ├── current -> target/host/0.13.0
      ├── data -> ~/.local/share/app_name
      └── target
          ├── aarch64-windows
          │   ├── 0.12.2
          │   └── 0.13.0
          ├── host -> x86_64-linux
          └── x86_64-linux
              ├── 0.12.2
              └── 0.13.0


    zh: host 不是简单地映射本机架构与系统！如果您用的是 riscv64gc linux 系统，
    但是有个商业软件只支持x86_64-linux 和 x86_64-windows，那么 host 会指向 x86_64-linux。
    en: host is not simply a mapping of the machine architecture and system!
    If you are using a riscv64gc Linux system, but a commercial software only supports
    x86_64-linux & x86_64-windows, then host will point to x86_64-linux.
  "#;

  eprintln!("{msg}")
}
