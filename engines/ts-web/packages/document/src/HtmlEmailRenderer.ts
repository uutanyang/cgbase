/**
 * HTML 邮件渲染器
 *
 * <p>使用 Puppeteer 将 HTML 模板转换为 PDF，支持内嵌样式。</p>
 */
export class HtmlEmailRenderer {
  /**
   * 渲染 HTML 模板为 PDF
   */
  static async renderToPdf(
    html: string,
    options: {
      format?: string;
      margin?: { top?: string; right?: string; bottom?: string; left?: string };
      printBackground?: boolean;
    } = {}
  ): Promise<Buffer> {
    const puppeteer = require('puppeteer');

    const browser = await puppeteer.launch({
      headless: true,
      args: ['--no-sandbox', '--disable-setuid-sandbox'],
    });

    try {
      const page = await browser.newPage();
      await page.setContent(html, { waitUntil: 'networkidle0' });

      const pdf = await page.pdf({
        format: options.format || 'A4',
        margin: options.margin || {
          top: '20mm',
          right: '20mm',
          bottom: '20mm',
          left: '20mm',
        },
        printBackground: options.printBackground ?? true,
      });

      return Buffer.from(pdf);
    } finally {
      await browser.close();
    }
  }

  /**
   * 创建邮件 HTML 模板
   */
  static createEmailTemplate(options: {
    title: string;
    content: string;
    footer?: string;
    logoUrl?: string;
  }): string {
    return `
      <!DOCTYPE html>
      <html>
      <head>
        <meta charset="UTF-8">
        <style>
          body {
            font-family: "Microsoft YaHei", "PingFang SC", sans-serif;
            margin: 0;
            padding: 0;
            background: #f5f5f5;
          }
          .email-container {
            max-width: 600px;
            margin: 20px auto;
            background: white;
            border-radius: 8px;
            overflow: hidden;
            box-shadow: 0 2px 8px rgba(0, 0, 0, 0.1);
          }
          .email-header {
            background: #0070f3;
            color: white;
            padding: 24px;
            text-align: center;
          }
          .email-header h1 {
            margin: 0;
            font-size: 20px;
          }
          .email-body {
            padding: 24px;
            line-height: 1.6;
            color: #333;
          }
          .email-footer {
            padding: 16px 24px;
            background: #f8f9fa;
            text-align: center;
            font-size: 12px;
            color: #999;
          }
        </style>
      </head>
      <body>
        <div class="email-container">
          <div class="email-header">
            ${options.logoUrl ? `<img src="${options.logoUrl}" alt="Logo" style="height: 40px; margin-bottom: 12px;" />` : ''}
            <h1>${options.title}</h1>
          </div>
          <div class="email-body">
            ${options.content}
          </div>
          ${options.footer ? `<div class="email-footer">${options.footer}</div>` : ''}
        </div>
      </body>
      </html>
    `;
  }
}
