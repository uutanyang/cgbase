package com.cgbase.common.exception;

import com.cgbase.common.response.ErrorCode;
import lombok.Getter;

/**
 * 业务异常基类
 *
 * <p>所有业务异常继承此类，统一异常处理格式。</p>
 *
 * <h2>使用示例</h2>
 * <pre>
 * throw new BusinessException(ErrorCode.MODEL_NOT_FOUND, "模型ID: " + modelId);
 * </pre>
 *
 * @author CGBase Team
 * @since 0.1.0
 */
@Getter
public class BusinessException extends RuntimeException {

    private static final long serialVersionUID = 1L;

    /**
     * 错误码
     */
    private final ErrorCode errorCode;

    /**
     * 详细消息
     */
    private final String detailMessage;

    /**
     * 创建业务异常
     */
    public BusinessException(ErrorCode errorCode) {
        super(errorCode.getMessage());
        this.errorCode = errorCode;
        this.detailMessage = errorCode.getMessage();
    }

    /**
     * 创建业务异常
     */
    public BusinessException(ErrorCode errorCode, String detailMessage) {
        super(detailMessage);
        this.errorCode = errorCode;
        this.detailMessage = detailMessage;
    }

    /**
     * 创建业务异常
     */
    public BusinessException(ErrorCode errorCode, String detailMessage, Throwable cause) {
        super(detailMessage, cause);
        this.errorCode = errorCode;
        this.detailMessage = detailMessage;
    }

    /**
     * 创建业务异常
     */
    public BusinessException(String message) {
        super(message);
        this.errorCode = ErrorCode.INTERNAL_ERROR;
        this.detailMessage = message;
    }

    /**
     * 创建业务异常
     */
    public BusinessException(String message, Throwable cause) {
        super(message, cause);
        this.errorCode = ErrorCode.INTERNAL_ERROR;
        this.detailMessage = message;
    }
}
