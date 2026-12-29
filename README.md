# aidoku-zh-sources

Aidoku 中文图源

> 本仓库已迁移至 Aidoku 0.7 的新图源格式（WASM + aidoku-rs `Source` trait），需要 Aidoku 0.7 或更高版本。

## 可选评论区

使用支持评论扩展的客户端时，可[添加评论源订阅](https://aidoku.app/add-source-list/?url=https://raw.githubusercontent.com/scutlzc/aidoku-zh-sources/main/comments/index.min.json)，然后检查图源更新。[支持范围与构建方法](comments/README.md)

## 如何使用

点击 [这里](https://aidoku.app/add-source-list/?url=https://raw.githubusercontent.com/scutlzc/aidoku-zh-sources/main/public/index.json) 将图源添加到 Aidoku 中。

如果添加不了，可以换成下面任意一个地址：

- GitHub Pages：`https://scutlzc.github.io/aidoku-zh-sources/`
- jsDelivr：`https://cdn.jsdelivr.net/gh/scutlzc/aidoku-zh-sources@main/public/index.json`
- GitHub Raw：`https://raw.githubusercontent.com/scutlzc/aidoku-zh-sources/main/public/index.json`

> 注意：地址要指向 `index.json` 本身（或 GitHub Pages 的目录地址）。直接填 Raw 的目录地址（结尾是 `/public/`）会返回 404，Aidoku 会提示「添加来源列表失败」。

## 图源列表

- [18漫画](https://18mh.org)
- [巴卡漫画](https://bakamh.com)
- [包子漫画1](https://www.baozimh.com)
- [包子漫画2](https://baozimh.org)
- [哔哩漫画](https://www.bilimanga.net)
- [拷贝漫画](https://www.mangacopy.com)（需在源设置里登入账号才能看章节与图片，站点已限制未登入阅读）
- [G站漫画](https://godamh.com)
- [Hanime1.me](https://hanime1.me/comics)
- [HO5HO](https://www.ho5ho.com)
- [Komiic漫画](https://komiic.com)
- [哔咔漫画](https://manhuabika.com)
- [漫画人](https://www.manhuaren.com)
- [漫客栈](https://www.mkzhan.com)
- [漫小肆韩漫](https://www.freexcomic.com)
- [MYCOMIC](https://mycomic.com/cn)
- [NoyAcg](https://noy1.top)
- [绅士漫画](https://www.wnacg.com)
- [言耽社](https://yandanshe.com)
- [再漫画](https://www.zaimanhua.com)
- [zero搬运网](https://zerobyw.github.io)
- [Nico](https://nicohub.cc/index?category=comic)
- [野蛮漫画](https://yemancomic.com)

### 站点维护中（可能取不到数据）

下面这些源的站点在 2026-11 体检时返回 Cloudflare / JS 挑战（403、`Just a moment...`、`正在验证浏览器`），源本身没有改动空间，等站点放开：

- 18漫画、巴卡漫画、包子漫画1、Hanime1.me、Nico

### 已移除（站点已停运或域名停放）

- ~~139漫画~~ `139mh.com`：域名停放，接口返回广告跳转
- ~~无敌漫画~~ `55dmh.com`：域名被劫持，跳随机站点
- ~~古风漫画~~ `gufengmh.com`：DNS 无记录
- ~~嗨皮漫画~~ `happymh.com`：DNS 无记录
- ~~漫画DB~~ `manhuadb.com`：域名停放
- ~~喵上漫画~~ `miaoshangmanhua.cc`：注册局 NXDOMAIN
- ~~动漫狂~~ `cartoonmad.com`：域名在 GoDaddy 挂售
- ~~韩漫库~~ `se8.us`：站点公告停止运行
- ~~vomic漫画~~ `vomicmh.com`：数据接口整体下线，站点改为纯前端页面，无可用的读取入口

