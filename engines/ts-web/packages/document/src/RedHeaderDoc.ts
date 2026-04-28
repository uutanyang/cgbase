import PDFDocument from 'pdfkit';
import { WriteStream } from 'fs';

export interface RedHeaderDocOptions {
  /** 发文机关 */
  issuingAuthority: string;
  /** 发文字号 */
  documentNumber: string;
  /** 签发人 */
  signer?: string;
  /** 标题 */
  title: string;
  /** 正文 */
  body: string;
  /** 抄送机关 */
  ccList?: string[];
  /** 印发机关 */
  printingAuthority?: string;
  /** 印发日期 */
  printingDate?: string;
  /** 附件 */
  attachments?: string[];
}

/**
 * GB/T 9704 红头文件生成器
 *
 * <p>实现标准红头文件排版：版头/正文/版记精准定位。</p>
 *
 * <h2>使用示例</h2>
 * <pre>
 * import { RedHeaderDoc } from '@cgbase/document';
 *
 * const doc = new RedHeaderDoc();
 * doc.generate({
 *   issuingAuthority: 'XX市人民政府',
 *   documentNumber: 'X政发〔2024〕1号',
 *   title: '关于XX的通知',
 *   body: '正文内容...',
 *   ccList: ['XX局', 'XX办'],
 * });
 *
 * doc.save('output.pdf');
 * </pre>
 */
export class RedHeaderDoc {
  private doc: PDFDocument;
  private readonly PAGE_WIDTH = 595.28; // A4 宽度 (pt)
  private readonly PAGE_HEIGHT = 841.89; // A4 高度 (pt)
  private readonly MARGIN_TOP = 80;
  private readonly MARGIN_BOTTOM = 80;
  private readonly MARGIN_LEFT = 90;
  private readonly MARGIN_RIGHT = 90;

  constructor() {
    this.doc = new PDFDocument({
      size: 'A4',
      margin: 0,
    });
  }

  /**
   * 生成红头文件
   */
  generate(options: RedHeaderDocOptions): PDFDocument {
    this.drawHeader(options);
    this.drawBody(options);
    this.drawFooter(options);
    return this.doc;
  }

  /**
   * 绘制版头
   */
  private drawHeader(options: RedHeaderDocOptions) {
    const { issuingAuthority, documentNumber, signer } = options;

    // 红色分隔线
    this.doc
      .fillColor('#FF0000')
      .rect(0, this.MARGIN_TOP - 10, this.PAGE_WIDTH, 2)
      .fill();

    // 发文机关 (红色大字居中)
    this.doc
      .fontSize(22)
      .fillColor('#FF0000')
      .font('Helvetica-Bold')
      .text(issuingAuthority, 0, 40, {
        align: 'center',
        width: this.PAGE_WIDTH,
      });

    // 发文字号
    this.doc
      .fontSize(12)
      .fillColor('#000000')
      .font('Helvetica')
      .text(documentNumber, this.MARGIN_LEFT, this.MARGIN_TOP - 30);

    // 签发人
    if (signer) {
      this.doc
        .fontSize(12)
        .text(`签发人：${signer}`, this.PAGE_WIDTH - this.MARGIN_RIGHT - 100, this.MARGIN_TOP - 30);
    }

    // 红色分隔线
    this.doc
      .fillColor('#FF0000')
      .rect(0, this.MARGIN_TOP + 10, this.PAGE_WIDTH, 1)
      .fill();
  }

  /**
   * 绘制正文
   */
  private drawBody(options: RedHeaderDocOptions) {
    const { title, body, attachments } = options;

    let y = this.MARGIN_TOP + 30;

    // 标题
    this.doc
      .fontSize(16)
      .font('Helvetica-Bold')
      .text(title, this.MARGIN_LEFT, y, {
        align: 'center',
        width: this.PAGE_WIDTH - this.MARGIN_LEFT - this.MARGIN_RIGHT,
      });

    y += 40;

    // 正文 (仿宋体，16pt)
    this.doc
      .fontSize(16)
      .font('Helvetica')
      .text(body, this.MARGIN_LEFT, y, {
        align: 'left',
        width: this.PAGE_WIDTH - this.MARGIN_LEFT - this.MARGIN_RIGHT,
        lineGap: 8,
      });

    y += this.doc.y - y + 20;

    // 附件
    if (attachments?.length) {
      y += 20;
      this.doc
        .fontSize(14)
        .font('Helvetica-Bold')
        .text('附件：', this.MARGIN_LEFT, y);

      y += 20;
      attachments.forEach((attachment, index) => {
        this.doc
          .fontSize(12)
          .font('Helvetica')
          .text(`${index + 1}. ${attachment}`, this.MARGIN_LEFT + 20, y);
        y += 18;
      });
    }
  }

  /**
   * 绘制版记
   */
  private drawFooter(options: RedHeaderDocOptions) {
    const { ccList, printingAuthority, printingDate } = options;

    let y = this.PAGE_HEIGHT - this.MARGIN_BOTTOM;

    // 分隔线
    this.doc
      .strokeColor('#000000')
      .lineWidth(0.5)
      .moveTo(this.MARGIN_LEFT, y)
      .lineTo(this.PAGE_WIDTH - this.MARGIN_RIGHT, y)
      .stroke();

    y += 15;

    // 抄送机关
    if (ccList?.length) {
      this.doc
        .fontSize(10)
        .font('Helvetica-Bold')
        .text('抄送：', this.MARGIN_LEFT, y);

      y += 12;
      this.doc
        .font('Helvetica')
        .text(ccList.join('，'), this.MARGIN_LEFT + 30, y, {
          width: this.PAGE_WIDTH - this.MARGIN_LEFT - this.MARGIN_RIGHT - 30,
        });

      y += 20;
    }

    // 印发机关和日期
    this.doc
      .fontSize(10)
      .font('Helvetica')
      .text(
        `${printingAuthority || ''} ${printingDate || ''}`,
        this.MARGIN_LEFT,
        this.PAGE_HEIGHT - 40,
        {
          width: this.PAGE_WIDTH - this.MARGIN_LEFT - this.MARGIN_RIGHT,
          align: 'center',
        },
      );
  }

  /**
   * 保存到文件
   */
  save(filePath: string): Promise<void> {
    return new Promise((resolve, reject) => {
      const stream = this.doc.pipe(require('fs').createWriteStream(filePath));
      stream.on('finish', resolve);
      stream.on('error', reject);
      this.doc.end();
    });
  }

  /**
   * 获取 PDF Buffer
   */
  toBuffer(): Promise<Buffer> {
    return new Promise((resolve, reject) => {
      const chunks: Buffer[] = [];
      this.doc.on('data', (chunk: Buffer) => chunks.push(chunk));
      this.doc.on('end', () => resolve(Buffer.concat(chunks)));
      this.doc.on('error', reject);
      this.doc.end();
    });
  }

  /**
   * 获取 PDF 流
   */
  toStream(): PDFDocument {
    return this.doc;
  }
}
