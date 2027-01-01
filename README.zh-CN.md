# 把三星 Galaxy Z Flip 5 变成 Linux 5G 路由器

[English](README.md)

把 Galaxy Z Flip 5（骁龙 8 Gen 2，主板代号 `b5q`）从安卓换成主线 Linux，当作一台常开的小服务器，并把 SIM 卡的 5G 网络通过热点分享出去。内屏坏了也没关系：所有操作都在**外屏**或 SSH 上完成。

![外屏界面](docs/images/outer-screen.png)

*画面由真实程序绘制，名称均为虚构。*

## 新界面

![外屏上的以卡片切换的应用、随手指升起的应用栏、快捷设置、电池、电话、短信、音乐、Wi-Fi 等页面](docs/images/apps.png)

外屏现在有了完整的手机界面，用 Rust 编写：主屏幕、快捷设置、电池健康、每个应用独立的页面，还可以用自己的频道列表看电视。编译方法见 [docs/outer-screen.md](docs/outer-screen.md)（英文）。*图片由程序本身绘制，内容均为虚构。*

## 已实现

- **5G / 4G 上网**：开机约 14 秒可用，断线自动重连
- **热点**：2.4 GHz Wi-Fi 6（兼容旧设备），访客与家庭网络隔离，无人使用时自动休眠
- **同时连接家里的 Wi-Fi**：支持 2.4 和 5 GHz，1–2 秒连上
- **外屏**：网速、设备数、电量、温度、热点开关、Wi-Fi 列表与键盘、访客扫码入网、随手机方向翻转
- **长期运行**：电量保持在 72–75 %，过热保护，死机自动重启，独立救援系统
- **功耗**：熄屏并开着热点时约 1 W

未实现：内屏（未尝试）、主摄和前摄、指纹、打电话。

## 注意

> **会清除安卓和手机上的全部数据。** 需要解锁 Bootloader，会失去保修，并永久触发 Knox。操作错误可能导致手机无法使用。

- 只在**一台**手机（SM-F731x）上测试过，其他机型的分区编号可能不同，请先核对。
- 这是一份完整的过程记录，不是一键安装包。内核模块、启动镜像和 Wi-Fi 文件已用本仓库重新构建并与运行中的手机比对，但整个安装过程没有从头重复过。
- 不包含任何三星或高通的固件，请从自己的手机中提取。

安装请看 [docs/safety.md](docs/safety.md)、[docs/install.md](docs/install.md) 和 [docs/firmware.md](docs/firmware.md)（英文）。

## 许可证

除内核部分和少数基于 GPL 项目的文件外，均为 MIT，详见 [THIRD_PARTY.md](THIRD_PARTY.md)。感谢 [Jerry-zirui](https://github.com/Jerry-zirui/postmarketOS_on_zflip5) 的主线移植工作，本项目建立在它之上。
