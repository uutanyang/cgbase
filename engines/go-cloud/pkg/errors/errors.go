// Package errors 提供统一的错误处理
// 定义错误类型体系和统一错误响应格式
package errors

import (
	"encoding/json"
	"fmt"
	"net/http"
)

// ErrorCode 错误码定义
type ErrorCode int

const (
	// 成功
	CodeSuccess ErrorCode = 0

	// 通用错误 1-99
	CodeUnknown         ErrorCode = 1
	CodeInvalidParam    ErrorCode = 2
	CodeNotFound        ErrorCode = 3
	CodeAlreadyExists   ErrorCode = 4
	CodePermissionDenied ErrorCode = 5
	CodeUnauthorized    ErrorCode = 6
	CodeTimeout         ErrorCode = 7
	CodeTooManyRequests ErrorCode = 8
	CodeServiceUnavailable ErrorCode = 9

	// 网关错误 100-199
	CodeGatewayError    ErrorCode = 100
	CodeRouteNotFound   ErrorCode = 101
	CodeUpstreamError   ErrorCode = 102
	CodeRateLimited     ErrorCode = 103
	CodeCircuitBreaker  ErrorCode = 104

	// 物联网错误 200-299
	CodeDeviceNotFound  ErrorCode = 200
	CodeDeviceOffline   ErrorCode = 201
	CodeProtocolError   ErrorCode = 202
	CodeModelNotFound   ErrorCode = 203

	// 数据库错误 300-399
	CodeDBError         ErrorCode = 300
	CodeDBConnection    ErrorCode = 301
	CodeDBQuery         ErrorCode = 302
	CodeDBInsert        ErrorCode = 303
	CodeDBUpdate        ErrorCode = 304
	CodeDBDelete        ErrorCode = 305

	// 第三方服务错误 400-499
	CodeExternalError   ErrorCode = 400
	CodeMQTTError       ErrorCode = 401
	CodeKafkaError      ErrorCode = 402
	CodeRedisError      ErrorCode = 403
	CodeNotificationError ErrorCode = 404
)

// Error 业务错误结构
type Error struct {
	Code    ErrorCode `json:"code"`
	Message string    `json:"message"`
	Detail  string    `json:"detail,omitempty"`
	Stack   string    `json:"stack,omitempty"`
}

// Error 实现 error 接口
func (e *Error) Error() string {
	if e.Detail != "" {
		return fmt.Sprintf("[%d] %s: %s", e.Code, e.Message, e.Detail)
	}
	return fmt.Sprintf("[%d] %s", e.Code, e.Message)
}

// ToJSON 转换为JSON
func (e *Error) ToJSON() string {
	data, _ := json.Marshal(e)
	return string(data)
}

// HTTPStatus 获取对应的HTTP状态码
func (e *Error) HTTPStatus() int {
	switch e.Code {
	case CodeSuccess:
		return http.StatusOK
	case CodeInvalidParam:
		return http.StatusBadRequest
	case CodeNotFound:
		return http.StatusNotFound
	case CodeAlreadyExists:
		return http.StatusConflict
	case CodeUnauthorized:
		return http.StatusUnauthorized
	case CodePermissionDenied:
		return http.StatusForbidden
	case CodeTooManyRequests:
		return http.StatusTooManyRequests
	case CodeTimeout:
		return http.StatusRequestTimeout
	case CodeServiceUnavailable:
		return http.StatusServiceUnavailable
	default:
		return http.StatusInternalServerError
	}
}

// New 创建错误
func New(code ErrorCode, message string) *Error {
	return &Error{
		Code:    code,
		Message: message,
	}
}

// NewWithDetail 创建带详情的错误
func NewWithDetail(code ErrorCode, message string, detail string) *Error {
	return &Error{
		Code:    code,
		Message: message,
		Detail:  detail,
	}
}

// Wrap 包装错误
func Wrap(err error, code ErrorCode, message string) *Error {
	if err == nil {
		return nil
	}
	return &Error{
		Code:    code,
		Message: message,
		Detail:  err.Error(),
	}
}

// WrapDefault 用默认错误码包装
func WrapDefault(err error) *Error {
	if err == nil {
		return nil
	}
	return &Error{
		Code:    CodeUnknown,
		Message: "未知错误",
		Detail:  err.Error(),
	}
}

// Is 判断是否为特定错误码
func Is(err error, code ErrorCode) bool {
	if e, ok := err.(*Error); ok {
		return e.Code == code
	}
	return false
}

// IsSuccess 是否成功
func IsSuccess(err error) bool {
	return err == nil || Is(err, CodeSuccess)
}

// 预定义常用错误
var (
	ErrUnknown         = New(CodeUnknown, "未知错误")
	ErrInvalidParam    = New(CodeInvalidParam, "参数错误")
	ErrNotFound        = New(CodeNotFound, "资源不存在")
	ErrAlreadyExists   = New(CodeAlreadyExists, "资源已存在")
	ErrPermissionDenied = New(CodePermissionDenied, "权限不足")
	ErrUnauthorized    = New(CodeUnauthorized, "未授权")
	ErrTimeout         = New(CodeTimeout, "请求超时")
	ErrTooManyRequests = New(CodeTooManyRequests, "请求过多")
	ErrServiceUnavailable = New(CodeServiceUnavailable, "服务不可用")
)

// 网关错误
var (
	ErrGatewayError    = New(CodeGatewayError, "网关错误")
	ErrRouteNotFound   = New(CodeRouteNotFound, "路由不存在")
	ErrUpstreamError   = New(CodeUpstreamError, "上游服务错误")
	ErrRateLimited     = New(CodeRateLimited, "请求被限流")
	ErrCircuitBreaker  = New(CodeCircuitBreaker, "熔断器已打开")
)

// 物联网错误
var (
	ErrDeviceNotFound  = New(CodeDeviceNotFound, "设备不存在")
	ErrDeviceOffline   = New(CodeDeviceOffline, "设备离线")
	ErrProtocolError   = New(CodeProtocolError, "协议解析错误")
	ErrModelNotFound   = New(CodeModelNotFound, "物模型不存在")
)

// Response 统一响应结构
type Response struct {
	Code    ErrorCode    `json:"code"`
	Message string       `json:"message"`
	Data    interface{}  `json:"data,omitempty"`
	Error   *ErrorDetail `json:"error,omitempty"`
}

// ErrorDetail 错误详情
type ErrorDetail struct {
	Detail string `json:"detail,omitempty"`
	Stack  string `json:"stack,omitempty"`
}

// Success 成功响应
func Success(data interface{}) *Response {
	return &Response{
		Code:    CodeSuccess,
		Message: "success",
		Data:    data,
	}
}

// Fail 失败响应
func Fail(err error) *Response {
	if err == nil {
		return Success(nil)
	}

	var e *Error
	if bizErr, ok := err.(*Error); ok {
		e = bizErr
	} else {
		e = WrapDefault(err)
	}

	return &Response{
		Code:    e.Code,
		Message: e.Message,
		Error: &ErrorDetail{
			Detail: e.Detail,
		},
	}
}

// FailWithCode 指定错误码的失败响应
func FailWithCode(code ErrorCode, message string) *Response {
	return &Response{
		Code:    code,
		Message: message,
	}
}