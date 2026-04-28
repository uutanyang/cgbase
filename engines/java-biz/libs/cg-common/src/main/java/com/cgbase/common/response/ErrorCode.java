package com.cgbase.common.response;

import lombok.AllArgsConstructor;
import lombok.Getter;

/**
 * 错误码枚举
 *
 * <p>统一定义业务错误码，遵循规范：</p>
 * <ul>
 *   <li>200: 成功</li>
 *   <li>400-499: 客户端错误</li>
 *   <li>500-599: 服务端错误</li>
 *   <li>1000-1999: 数据模型相关错误</li>
 *   <li>2000-2999: 流程引擎相关错误</li>
 *   <li>3000-3999: 规则引擎相关错误</li>
 *   <li>4000-4999: 权限相关错误</li>
 * </ul>
 *
 * @author CGBase Team
 * @since 0.1.0
 */
@Getter
@AllArgsConstructor
public enum ErrorCode {

    // 通用错误
    SUCCESS(200, "成功"),
    BAD_REQUEST(400, "请求参数错误"),
    UNAUTHORIZED(401, "未授权"),
    FORBIDDEN(403, "禁止访问"),
    NOT_FOUND(404, "资源不存在"),
    METHOD_NOT_ALLOWED(405, "请求方法不允许"),
    CONFLICT(409, "资源冲突"),
    TOO_MANY_REQUESTS(429, "请求过于频繁"),
    INTERNAL_ERROR(500, "服务器内部错误"),
    SERVICE_UNAVAILABLE(503, "服务不可用"),

    // 数据模型错误 (1000-1999)
    MODEL_NOT_FOUND(1001, "数据模型不存在"),
    FIELD_NOT_FOUND(1002, "字段不存在"),
    MODEL_VERSION_CONFLICT(1003, "模型版本冲突"),
    FORMULA_CALCULATION_ERROR(1004, "公式计算错误"),
    SPATIAL_FIELD_ERROR(1005, "空间字段错误"),
    TIMESERIES_BINDING_ERROR(1006, "时序绑定错误"),

    // 流程引擎错误 (2000-2999)
    PROCESS_NOT_FOUND(2001, "流程定义不存在"),
    PROCESS_INSTANCE_NOT_FOUND(2002, "流程实例不存在"),
    TASK_NOT_FOUND(2003, "任务不存在"),
    TASK_ALREADY_COMPLETED(2004, "任务已完成"),
    GATEWAY_ERROR(2005, "网关执行错误"),
    SUBPROCESS_ERROR(2006, "子流程执行错误"),
    BOUNDARY_EVENT_ERROR(2007, "边界事件错误"),
    COUNTERSIGN_ERROR(2008, "会签错误"),
    ROUTING_ERROR(2009, "审批人路由错误"),
    SIMULATION_ERROR(2010, "流程仿真错误"),
    HOT_UPGRADE_ERROR(2011, "热升级错误"),

    // 规则引擎错误 (3000-3999)
    RULE_NOT_FOUND(3001, "规则不存在"),
    RULE_VERSION_CONFLICT(3002, "规则版本冲突"),
    RULE_DEPLOY_ERROR(3003, "规则部署错误"),
    RULE_CONFLICT_DETECTED(3004, "检测到规则冲突"),
    DECISION_TABLE_ERROR(3005, "决策表错误"),

    // 权限错误 (4000-4999)
    PERMISSION_DENIED(4001, "权限拒绝"),
    RBAC_CHECK_FAILED(4002, "RBAC 检查失败"),
    ABAC_CHECK_FAILED(4003, "ABAC 检查失败"),
    ROW_PERMISSION_DENIED(4004, "行级权限拒绝"),
    COLUMN_PERMISSION_DENIED(4005, "列级权限拒绝"),

    // 自动化错误 (5000-5999)
    TRIGGER_NOT_FOUND(5001, "触发器不存在"),
    TRIGGER_EXECUTION_ERROR(5002, "触发器执行错误"),
    NODE_EXECUTION_ERROR(5003, "编排节点执行错误"),
    RETRY_EXHAUSTED(5004, "重试次数耗尽"),
    DEAD_LETTER_ERROR(5005, "死信队列错误"),

    // Human-in-the-loop 错误 (6000-6999)
    HUMAN_LOOP_TIMEOUT(6001, "人工确认超时"),
    HUMAN_LOOP_REJECTED(6002, "人工确认拒绝"),
    SIGNATURE_VERIFICATION_FAILED(6003, "签章验证失败"),

    // 集成错误 (7000-7999)
    RUST_SERVICE_ERROR(7001, "Rust 服务调用失败"),
    GO_SERVICE_ERROR(7002, "Go 服务调用失败"),
    PYTHON_SERVICE_ERROR(7003, "Python 服务调用失败"),
    GRPC_COMMUNICATION_ERROR(7004, "gRPC 通信错误");

    /**
     * 错误码
     */
    private final Integer code;

    /**
     * 错误消息
     */
    private final String message;
}
