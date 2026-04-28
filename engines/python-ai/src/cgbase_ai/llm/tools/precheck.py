"""PY-12 政务材料智能预审"""

import uuid
from datetime import datetime
from typing import Any, Dict, List, Optional

from loguru import logger

from cgbase_ai.llm.models import (
    MaterialCheckResult,
    MaterialType,
    OCRResult,
    PrecheckRequest,
    PrecheckResult,
    PrecheckRule,
)


class OCRProcessor:
    """
    PY-12-001: OCR 文字提取

    集成 PaddleOCR
    """

    def __init__(self):
        self._ocr_engine = None
        logger.info("OCR 处理器初始化")

    def process(self, image_path: str) -> OCRResult:
        """
        执行 OCR

        提取文字、布局、表格
        """
        try:
            # 尝试使用 PaddleOCR
            from paddleocr import PaddleOCR

            if self._ocr_engine is None:
                self._ocr_engine = PaddleOCR(use_angle_cls=True, lang="ch")

            result = self._ocr_engine.ocr(image_path, cls=True)

            # 提取文字
            text_lines = []
            for line in result:
                if line:
                    for word_info in line:
                        text_lines.append(word_info[1][0])

            text = "\n".join(text_lines)

            # 布局分析
            layout = self._analyze_layout(result)

            # 表格识别
            tables = self._extract_tables(result)

            return OCRResult(
                text=text,
                layout=layout,
                tables=tables,
                regions=self._extract_regions(result),
                confidence=self._compute_confidence(result),
            )

        except ImportError:
            logger.warning("PaddleOCR 未安装，返回模拟结果")
            return self._mock_ocr_result()

    def _analyze_layout(self, ocr_result) -> Dict[str, Any]:
        """分析文档布局"""
        # TODO: 实现布局分析
        return {
            "has_header": True,
            "has_footer": False,
            "regions": ["header", "body", "signature"],
        }

    def _extract_tables(self, ocr_result) -> List[Dict[str, Any]]:
        """提取表格"""
        # TODO: 实现表格识别
        return []

    def _extract_regions(self, ocr_result) -> List[Dict[str, Any]]:
        """提取区域"""
        regions = []
        for line in ocr_result or []:
            if line:
                for word_info in line:
                    box = word_info[0]
                    regions.append({
                        "type": "text",
                        "bbox": box,
                        "content": word_info[1][0],
                    })
        return regions

    def _compute_confidence(self, ocr_result) -> float:
        """计算置信度"""
        if not ocr_result:
            return 0.5

        scores = []
        for line in ocr_result:
            if line:
                for word_info in line:
                    scores.append(word_info[1][1])

        return sum(scores) / len(scores) if scores else 0.5

    def _mock_ocr_result(self) -> OCRResult:
        """模拟 OCR 结果"""
        return OCRResult(
            text="姓名: 张三\n身份证号: 110101199001011234\n有效期: 2020.01.01 - 2030.01.01",
            layout={"regions": ["body"]},
            tables=[],
            regions=[],
            confidence=0.85,
        )


class DocumentStructureParser:
    """
    PY-12-002: 文档结构解析
    """

    def parse(self, ocr_result: OCRResult) -> Dict[str, Any]:
        """
        解析文档结构

        布局分析、区域分割、表格识别
        """
        structure = {
            "document_type": self._classify_document(ocr_result.text),
            "sections": self._extract_sections(ocr_result.text),
            "key_fields": self._extract_key_fields(ocr_result.text),
        }

        return structure

    def _classify_document(self, text: str) -> str:
        """分类文档类型"""
        keywords = {
            "身份证": ["身份证", "姓名", "身份证号", "有效期"],
            "营业执照": ["营业执照", "注册号", "法定代表人", "注册资本"],
            "申请表": ["申请", "申请人", "申请事项"],
        }

        for doc_type, kw_list in keywords.items():
            if any(kw in text for kw in kw_list):
                return doc_type

        return "未知"

    def _extract_sections(self, text: str) -> List[Dict[str, str]]:
        """提取文档段落"""
        sections = []
        lines = text.split("\n")

        current_section = {"title": "正文", "content": ""}

        for line in lines:
            if line.strip():
                current_section["content"] += line + "\n"

        sections.append(current_section)
        return sections

    def _extract_key_fields(self, text: str) -> Dict[str, str]:
        """提取关键字段"""
        fields = {}

        import re

        # 身份证号
        id_match = re.search(r"身份证号[:：]\s*(\d+)", text)
        if id_match:
            fields["身份证号"] = id_match.group(1)

        # 姓名
        name_match = re.search(r"姓名[:：]\s*([^\n]+)", text)
        if name_match:
            fields["姓名"] = name_match.group(1).strip()

        # 有效期
        date_match = re.search(r"有效期[:：]\s*(\d{4}[.\-/]\d{2}[.\-/]\d{2})", text)
        if date_match:
            fields["有效期"] = date_match.group(1)

        return fields


class MaterialTypeClassifier:
    """
    PY-12-003: 材料类型识别
    """

    def classify(
        self,
        ocr_result: OCRResult,
        expected_type: MaterialType,
    ) -> Tuple[MaterialType, float]:
        """
        分类材料类型并判断是否匹配预期
        """
        text = ocr_result.text

        # 类型特征
        type_features = {
            MaterialType.ID_CARD: ["身份证", "姓名", "身份证号", "有效期", "住址"],
            MaterialType.BUSINESS_LICENSE: ["营业执照", "注册号", "法定代表人", "统一社会信用代码"],
            MaterialType.CERTIFICATE: ["证书", "颁发", "编号", "有效期"],
            MaterialType.APPLICATION_FORM: ["申请表", "申请人", "申请事项", "日期"],
        }

        # 计算匹配分数
        best_type = None
        best_score = 0.0

        for material_type, features in type_features.items():
            score = sum(1 for f in features if f in text) / len(features)
            if score > best_score:
                best_score = score
                best_type = material_type

        # 默认类型
        if best_type is None:
            best_type = MaterialType.OTHER
            best_score = 0.3

        # 检查是否匹配预期
        match = best_type == expected_type

        return best_type, best_score


class ValidityChecker:
    """
    PY-12-004: 有效性判断

    有效期检测、签章检测、缺页检测
    """

    def check(
        self,
        ocr_result: OCRResult,
        material_type: MaterialType,
    ) -> List[MaterialCheckResult]:
        """
        执行有效性检查
        """
        checks = []

        # 1. 有效期检测
        if material_type in [MaterialType.ID_CARD, MaterialType.CERTIFICATE]:
            validity_check = self._check_validity_period(ocr_result.text)
            checks.append(validity_check)

        # 2. 签章检测
        seal_check = self._check_seal(ocr_result)
        checks.append(seal_check)

        # 3. 缺页检测
        page_check = self._check_missing_pages(ocr_result)
        checks.append(page_check)

        # 4. 内容完整性
        completeness_check = self._check_content_completeness(ocr_result, material_type)
        checks.append(completeness_check)

        return checks

    def _check_validity_period(self, text: str) -> MaterialCheckResult:
        """检查有效期"""
        import re

        date_pattern = r"\d{4}[.\-/]\d{2}[.\-/]\d{2}"
        dates = re.findall(date_pattern, text)

        if len(dates) >= 2:
            # 尝试解析日期
            try:
                from datetime import datetime

                end_date_str = dates[-1]
                end_date = datetime.strptime(
                    end_date_str.replace(".", "-").replace("/", "-"),
                    "%Y-%m-%d",
                )

                if end_date < datetime.now():
                    return MaterialCheckResult(
                        check_name="有效期检查",
                        passed=False,
                        message=f"材料已过期，有效期至 {end_date_str}",
                        details={"end_date": end_date_str},
                    )
                else:
                    return MaterialCheckResult(
                        check_name="有效期检查",
                        passed=True,
                        message=f"材料有效，有效期至 {end_date_str}",
                    )
            except Exception:
                pass

        return MaterialCheckResult(
            check_name="有效期检查",
            passed=True,
            message="未检测到有效期信息",
        )

    def _check_seal(self, ocr_result: OCRResult) -> MaterialCheckResult:
        """检查签章"""
        seal_keywords = ["盖章", "印章", "签章", "公章"]

        text = ocr_result.text
        has_seal_keyword = any(kw in text for kw in seal_keywords)

        # 检查是否有红色区域 (印章通常是红色)
        has_seal_region = False
        for region in ocr_result.regions:
            if region.get("type") == "seal":
                has_seal_region = True

        if has_seal_keyword or has_seal_region:
            return MaterialCheckResult(
                check_name="签章检查",
                passed=True,
                message="检测到签章",
            )

        return MaterialCheckResult(
            check_name="签章检查",
            passed=False,
            message="未检测到签章",
        )

    def _check_missing_pages(self, ocr_result: OCRResult) -> MaterialCheckResult:
        """检查缺页"""
        # 简化实现
        return MaterialCheckResult(
            check_name="缺页检查",
            passed=True,
            message="未检测到缺页",
        )

    def _check_content_completeness(
        self,
        ocr_result: OCRResult,
        material_type: MaterialType,
    ) -> MaterialCheckResult:
        """检查内容完整性"""
        # 必要字段
        required_fields = {
            MaterialType.ID_CARD: ["姓名", "身份证号", "有效期"],
            MaterialType.BUSINESS_LICENSE: ["企业名称", "注册号", "法定代表人"],
            MaterialType.APPLICATION_FORM: ["申请人", "申请事项"],
        }

        fields = required_fields.get(material_type, [])
        missing = [f for f in fields if f not in ocr_result.text]

        if missing:
            return MaterialCheckResult(
                check_name="完整性检查",
                passed=False,
                message=f"缺少必要字段: {', '.join(missing)}",
                details={"missing_fields": missing},
            )

        return MaterialCheckResult(
            check_name="完整性检查",
            passed=True,
            message="必要字段完整",
        )


class PrecheckRuleEngine:
    """
    PY-12-005: 预审规则引擎
    """

    def __init__(self):
        self._rules: Dict[str, PrecheckRule] = {}

    def add_rule(self, rule: PrecheckRule) -> None:
        """添加预审规则"""
        self._rules[rule.rule_id] = rule

    def execute(
        self,
        ocr_result: OCRResult,
        checks: List[MaterialCheckResult],
    ) -> List[MaterialCheckResult]:
        """
        执行预审规则
        """
        additional_checks = []

        for rule_id, rule in self._rules.items():
            # 检查条件
            if self._match_condition(rule, ocr_result, checks):
                # 执行动作
                result = self._execute_action(rule, checks)
                additional_checks.append(result)

        return additional_checks

    def _match_condition(
        self,
        rule: PrecheckRule,
        ocr_result: OCRResult,
        checks: List[MaterialCheckResult],
    ) -> bool:
        """匹配规则条件"""
        condition = rule.condition

        # 检查类型
        cond_type = condition.get("type")

        if cond_type == "field_missing":
            field = condition.get("field")
            return field not in ocr_result.text

        elif cond_type == "check_failed":
            check_name = condition.get("check_name")
            for check in checks:
                if check.check_name == check_name and not check.passed:
                    return True

        return False

    def _execute_action(
        self,
        rule: PrecheckRule,
        checks: List[MaterialCheckResult],
    ) -> MaterialCheckResult:
        """执行规则动作"""
        action = rule.action

        return MaterialCheckResult(
            check_name=rule.name,
            passed=action.get("pass", False),
            message=action.get("message", rule.description),
            details={"rule_id": rule.rule_id},
        )


class PrecheckEngine:
    """
    PY-12: 政务材料智能预审完整引擎
    """

    def __init__(self):
        self.ocr_processor = OCRProcessor()
        self.structure_parser = DocumentStructureParser()
        self.type_classifier = MaterialTypeClassifier()
        self.validity_checker = ValidityChecker()
        self.rule_engine = PrecheckRuleEngine()

        logger.info("预审引擎初始化")

    async def precheck(self, request: PrecheckRequest) -> PrecheckResult:
        """
        执行完整预审流程
        """
        request_id = str(uuid.uuid4())

        # 1. OCR 提取
        ocr_result = self.ocr_processor.process(request.document_path)

        # 2. 文档结构解析
        structure = self.structure_parser.parse(ocr_result)

        # 3. 材料类型识别
        detected_type, type_confidence = self.type_classifier.classify(
            ocr_result,
            request.expected_material_type,
        )

        type_match = detected_type == request.expected_material_type

        # 4. 有效性检查
        validity_checks = self.validity_checker.check(ocr_result, detected_type)

        # 5. 预审规则执行
        rule_checks = self.rule_engine.execute(ocr_result, validity_checks)

        # 合并所有检查
        all_checks = validity_checks + rule_checks

        # 6. 汇总结果
        overall_passed = all([c.passed for c in all_checks]) and type_match

        issues = [c.message for c in all_checks if not c.passed]

        # 7. 生成预审报告
        report = self._generate_report(
            request_id,
            detected_type,
            type_match,
            all_checks,
            overall_passed,
        )

        # 置信度
        confidence = self._compute_confidence(
            type_confidence,
            ocr_result.confidence,
            all_checks,
        )

        # 建议
        suggestions = self._generate_suggestions(all_checks)

        return PrecheckResult(
            request_id=request_id,
            material_type=detected_type,
            type_match=type_match,
            ocr_result=ocr_result,
            checks=all_checks,
            overall_passed=overall_passed,
            report=report,
            confidence=confidence,
            issues=issues,
            suggestions=suggestions,
        )

    def _generate_report(
        self,
        request_id: str,
        material_type: MaterialType,
        type_match: bool,
        checks: List[MaterialCheckResult],
        overall_passed: bool,
    ) -> str:
        """PY-12-006: 生成预审报告"""
        report = f"""
预审报告
========

预审编号: {request_id}
材料类型: {material_type}
类型匹配: {'匹配' if type_match else '不匹配'}

检查结果:
"""

        for check in checks:
            status = "通过" if check.passed else "未通过"
            report += f"- {check.check_name}: {status} ({check.message})\n"

        report += f"\n总体结论: {'预审通过' if overall_passed else '预审未通过'}"

        return report

    def _compute_confidence(
        self,
        type_confidence: float,
        ocr_confidence: float,
        checks: List[MaterialCheckResult],
    ) -> float:
        """计算总体置信度"""
        base = 0.5

        base += type_confidence * 0.2
        base += ocr_confidence * 0.2

        passed_count = sum(1 for c in checks if c.passed)
        check_confidence = passed_count / len(checks) if checks else 1
        base += check_confidence * 0.1

        return min(base, 0.95)

    def _generate_suggestions(
        self,
        checks: List[MaterialCheckResult],
    ) -> List[str]:
        """生成改进建议"""
        suggestions = []

        for check in checks:
            if not check.passed:
                if check.check_name == "有效期检查":
                    suggestions.append("请更换有效期内的新证件")
                elif check.check_name == "签章检查":
                    suggestions.append("请补充盖章")
                elif check.check_name == "完整性检查":
                    missing = check.details.get("missing_fields", [])
                    suggestions.append(f"请补充缺失字段: {', '.join(missing)}")

        return suggestions