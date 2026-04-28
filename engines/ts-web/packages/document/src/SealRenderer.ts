import PDFDocument from 'pdfkit';

/**
 * 骑缝章渲染器
 *
 * <p>实现多页文档骑缝章精准定位渲染。</p>
 */
export class SealRenderer {
  /**
   * 在 PDF 页面边缘绘制骑缝章
   */
  static renderSealAcrossPages(doc: PDFDocument, totalPages: number, sealImage: Buffer) {
    for (let i = 0; i < totalPages - 1; i++) {
      doc.addPage();
      const page = doc.page;

      // 骑缝章位置：页面右侧边缘
      const sealWidth = 60;
      const sealHeight = 60;
      const x = page.width - sealWidth / 2;
      const y = page.height / 2 - sealHeight / 2;

      doc.image(sealImage, x, y, {
        width: sealWidth,
        height: sealHeight,
        opacity: 0.7,
      });
    }
  }

  /**
   * 在单页绘制印章
   */
  static renderSeal(
    doc: PDFDocument,
    sealImage: Buffer,
    x: number,
    y: number,
    options: { width?: number; height?: number; opacity?: number } = {}
  ) {
    doc.image(sealImage, x, y, {
      width: options.width || 80,
      height: options.height || 80,
      opacity: options.opacity || 0.8,
    });
  }
}
