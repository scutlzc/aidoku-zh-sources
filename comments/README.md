# Aidoku 中文评论源

[添加评论源订阅](https://aidoku.app/add-source-list/?url=https://raw.githubusercontent.com/scutlzc/aidoku-zh-sources/main/comments/index.min.json) · [查看版本和下载路径](index.json)

需要支持 `mangaComments: pageDescription.v1` 的 Aidoku 客户端。添加订阅后，在图源管理中检查更新。同一个 ID 会匹配兼容的最高版本。仍可保留其他订阅。标准客户端不会显示此扩展的评论入口。

评论来自作品所在平台。打开评论页才请求数据。支持的范围取决于原站，部分站点只提供详情页中的几条书评或评论预览。回复和翻页只在有相应数据时显示。图源没有发帖、点赞或修改评论的功能。

## 本次验证

| 范围 | 图源 ID（省略 zh.） |
| --- | --- |
| 在线读取到评论或书评 | bilicomic、bilimanga、bilinovel、boylove、copymanga、freexcomic、ho5ho、jmcomic、komiic、komiic2、linovelib、manhuagui、manwa、mkzhan、msxhm、rumanhua、wmanhua、wmh1234、wnacg、yumanhua、zaimanhua、zaimanhuanovel、zerobyw、zerobywns |
| 需要登录，使用模拟数据验证了解析和回复 | manhuabika、picacomic、noyacg、noyacg2、noy1、yandanshe |

哔咔和新版 NOY 沿用图源登录。旧版 NOY 和言耽社需在图源设置的“登录评论区”中单独登录。旧版 NOY 通过原站公布的数字作品 ID 映射访问新站，原有阅读接口的可用性取决于旧站。rumanhua 与 yumanhua 沿用站方 HTTP 服务，评论以明文传输。

## 构建

注册表在 [build.py](build.py) 的 SOURCES 中。每条记录指定上游、版本和适配器。构建时从 Git 对象提取固定版本到临时目录，应用补丁并使用 locks 中的 Cargo.lock。图源通过 PageDescriptionProvider 导出可选能力。索引及包直接保存在本目录，独立于根目录的 Pages 构建。

准备 Python 3、Rust（含 wasm32-unknown-unknown 目标）和 aidoku CLI。在本仓库的同级目录放置 [community](https://github.com/Aidoku-Community/sources/tree/702aa4dd032e2a4a5b61a6c4b0f79afc98b19090) 和 [blue](https://github.com/0BlueYan0/aidoku-new-zh-sources/tree/db2ddc6537d1126cad23224871eb2c37e757ae42) 两个仓库，也可用 UPSTREAMS 指定其父目录。三个仓库均需包含 build.py 中 PINS 对应的提交。

```sh
python3 comments/build.py
python3 comments/build.py copymanga index
python3 comments/verify.py
```

第一条命令重建全部包并生成索引。第二条只重建指定源并刷新索引。第三条校验现有分发文件。上游 MIT 许可见 [licenses](licenses)。
