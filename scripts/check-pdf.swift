// Validate the HELLOMARK_VERIFY_OUTPUT fixture using the macOS PDF reader.
import PDFKit

guard CommandLine.arguments.count == 2,
      let pdf = PDFDocument(url: URL(fileURLWithPath: CommandLine.arguments[1])) else {
    fatalError("Usage: swift scripts/check-pdf.swift /path/to/report.pdf")
}

precondition(pdf.pageCount > 3, "Expected a multi-page document")
let text = (pdf.string ?? "").components(separatedBy: .whitespacesAndNewlines).joined()
for needle in ["写作报告", "验收章节", "中文内容", "constvalue=42;", "文末验收"] {
    precondition(text.contains(needle), "Missing content: \(needle)")
}
for i in 1...160 {
    let paragraph = "段落\(i)测试连续跨页的正文。"
    precondition(text.components(separatedBy: paragraph).count == 2, "Missing or repeated paragraph \(i)")
}
for i in 0..<pdf.pageCount {
    let page = pdf.page(at: i)!
    let box = page.bounds(for: .mediaBox)
    precondition(abs(box.width - 595) < 1 && abs(box.height - 842) < 1, "Expected A4")
    precondition(!(page.string ?? "").isEmpty, "Empty page \(i + 1)")
}
print("PASS \(pdf.pageCount) A4 pages, 160 unique paragraphs, table, code and unsaved final edit")
