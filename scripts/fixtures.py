"""Rebuild the synthetic benchmarks outside the application bundle."""

from pathlib import Path


def build():
    out = Path(__file__).resolve().parents[1] / "target" / "fixtures"
    out.mkdir(parents=True, exist_ok=True)
    intro = "# 评测\n\n前一段\n\n"
    para = "包含 **加粗** 、*斜体*、`inline` 和 [链接文字](https://example.org/test) 的说明，HelloMark 中文写作。\n\n"
    code = 'const item = items.map(x => ({ count: x.count + 1, title: "示例" }));\n'
    table = "| 组件 | 说明 | 状态 |\n| --- | --- | --- |\n"
    table += "| 编辑 | **加粗文本** 和 `inline` 测试 | 编辑中 |\n" * 6
    section = para * 3 + "```ts\n" + code * 9 + "```\n\n" + table + "\n" + para
    for count, name in [(20, "small"), (350, "mixed")]:
        body = "".join(f"## 节点-{i+1}-目标\n\n{section}" for i in range(count))
        (out / f"{name}.md").write_text(intro + body + "\n\n结尾", encoding="utf-8", newline="\n")

    # Repeat complete sections. Pad to an exact decimal MB with blank lines.
    chunk = ("## 合成样本\n\n" + section).encode("utf-8")
    for size in (1, 10):
        full, tail = divmod(size * 1_000_000, len(chunk))
        (out / f"open-{size}.md").write_bytes(chunk * full + b"\n" * tail)

    for count in (20, 1000):
        body = "| ID | 项目 | 内容 | 状态 | 备注 |\n|--|--|--|--|--|\n"
        body += "| 01 | Test | 详情 | 通过 | 备注 |\n" * count
        (out / f"table{count}.md").write_text(intro + body + "\n结尾", encoding="utf-8", newline="\n")

    long_line = '```ts\nconst message = "' + "example" * 60 + '";\nconst next = 42;\n```\n\n后文\n'
    cell = """| 项目 | 实现说明 | 状态 |
|---|---|---|
| 编辑 | 这是一段包含 **加粗文字** 和 `inline` 的实现说明，同时还有一个[项目链接](https://example.org/tech)供大家参考。真实写作需要关注文字是否被隐藏，还需要关注聚焦之后的布局变化。 | 进行中 |
| 其他 | 说明 | 待定 |

下方正文

```ts
const word = "HelloMark";
const other = 42;
```

后续正文

结尾

## 长行测试

"""
    (out / "code.md").write_text(intro + long_line, encoding="utf-8", newline="\n")
    (out / "cell.md").write_text(intro + cell + long_line, encoding="utf-8", newline="\n")


if __name__ == "__main__":
    build()
