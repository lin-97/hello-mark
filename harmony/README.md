# HelloMark 鸿蒙电脑版

本工程用于验证 HarmonyOS 5.1（API 18）电脑上的 Markdown 编辑体验。设备类型为 `2in1`，包名为 `app.hellomd.desktop`。内置 Web 资源随 HAP 分发，运行时无需 Vite 服务。

## 打开工程

- 拿到工程压缩包后，解压并用 DevEco Studio 打开其中的 `harmony/` 目录。压缩包包含构建好的网页，可以直接同步工程并构建 entry 模块。
- 从 Git 检出时，先在仓库根目录使用 Node.js 24 执行 `npm ci` 和 `npm run build:harmony`。修改前端后重新执行后一个命令，生成的网页位于 `harmony/entry/src/main/resources/rawfile/web/`。
- 连接真机前，在 DevEco Studio 中为当前设备和包名配置调试签名。工程和未签名 HAP 均不含证书或私钥。未签名 HAP 不能直接安装到普通真机。

## 命令行构建

前端使用系统 Node.js 24。原生打包验证使用华为 Command Line Tools 5.1.0.840、SDK 5.1.0.125、Hvigor 5.18.5、ohpm 5.1.3 和 JDK 17。将工具链的 `bin` 目录加入 PATH 后，在仓库根目录执行以下命令。

```sh
npm ci
npm run package:harmony
```

如果工程压缩包中已有网页，只需进入 `harmony/` 目录执行原生打包步骤。

```sh
ohpm install
hvigorw --mode module -p module=entry@default -p product=default -p buildMode=debug assembleHap --no-daemon
```

未配置签名时，产物为 `entry/build/default/outputs/default/entry-default-unsigned.hap`。Linux 上资源编译器需要系统提供 `libGL.so.1`。在 Ubuntu 22.04 上安装 `libgl1`，将 `DEVECO_SDK_HOME` 指向命令行工具中的 `sdk` 目录，并在运行原生打包步骤前配置动态库路径。

```sh
export LD_LIBRARY_PATH="$DEVECO_SDK_HOME/default/openharmony/previewer/common/bin:$DEVECO_SDK_HOME/default/hms/toolchains/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
```

## 当前能力和限制

- ArkUI 的 Web 组件承载 React 和 CodeMirror 6。应用声明 INTERNET 权限以使用虚拟 HTTPS 地址。页面和脚本请求由 [ArkWeb 拦截器](https://developer.huawei.com/consumer/cn/doc/harmonyos-Guides/web-component-intercept-capab-usage/)映射到包内资源，其余地址返回 404。文件接口仅向应用首页开放。
- [系统文件选择器](https://developer.huawei.com/consumer/cn/doc/harmonyOS-guides/select-user-file/)授予单个文件的临时访问权限。支持 UTF-8 的 `.md`、`.markdown` 和 `.mdown`。外部文件的最近记录与收藏只保留在本次会话中。重启后保存恢复的草稿会再次选择目标。
- 文件服务使用 ArkTS，按修改时间与大小比对磁盘版本。写入使用已授权文件的描述符，缺少桌面 Rust 服务的同目录原子替换能力。测试时请使用副本。
- 初始文档为空白。可通过设置或侧栏底部的主题按钮切换浅色、深色和跟随系统。粘贴的 PNG、JPEG、GIF 和 WebP 图片嵌入 Markdown。目录授权、工作区搜索、文件监听、图片单独落盘、导出 HTML 和 Rust 原生模块尚未接入。桌面版构建不依赖 HarmonyOS SDK。

## 自动化与真机验收

在仓库根目录执行 `npm run test:harmony`。测试默认使用 Chrome，可用 `BROWSER_CHANNEL` 指定其他已安装的 Chromium 通道。测试将实际的 `DocumentBridge.ets` 转译后接入 Node 临时文件与模拟的系统接口，加载鸿蒙生产资源并执行编辑和保存操作。真实的 ArkWeb 进程通信、文件选择器和输入法需在设备上验证。

| 真机操作 | 预期结果 |
| --- | --- |
| 断网冷启动，切换主题后重启 | 无草稿时直接显示空白文档，主题保留，跟随系统时响应系统变化 |
| 粘贴截图，保存后重新打开 | 图片预览正常，正文和图片完整，字数不含图片编码 |
| 打开含代码、表格和标题的文档并缩放窗口 | 即时排版、彩色代码、表格和大纲正常显示，侧栏可收起 |
| 在正文、代码块和表格中输入拼音，选词、撤销并按 Ctrl+/ | 候选位置正确，无重复上屏、丢字或光标跳动，切换模式后内容一致 |
| Ctrl+O 打开带 BOM、CRLF 和中文文件名的副本，编辑后 Ctrl+S，关闭再打开 | 文件名和正文正常，BOM 与换行保留，保存未弹出下载窗口 |
| 新建后取消保存，再用 Ctrl+Shift+S 另存 | 取消后保留未保存状态，确认后生成可重新打开的文件 |
| 在另一应用修改同一文件，再保存本地修改 | 提示磁盘版本冲突，可以重新加载或另存副本 |
| 打开 10.8 MB 样本，滚动到文末再返回，连续输入后保存重开 | 无白屏或内容截断。记录机型、系统版本、首屏时间、输入延迟与滚动表现 |

生成与自动化测试相同的长文样本时，在空目录运行以下命令。

```sh
node -e "const p='用中文和 English 连续编写长篇 Markdown 文档。\n\n'; require('node:fs').writeFileSync('HelloMark-10MB.md','# 长文\n\n'+p.repeat(179999)+p.replace('用中文','文末行'),{flag:'wx'})"
```
