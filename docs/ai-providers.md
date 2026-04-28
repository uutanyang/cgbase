# AI 接口对接能力文档

## 概述

CGBase 平台提供统一的大模型接入网关（LLMGateway），支持国内外主流 LLM 提供商的快速切换，屏蔽各厂商 API 差异。

## 支持的 LLM 提供商

### 国内模型

| Provider ID | 提供商 | 默认模型 | API 地址 | 特性 |
|:---|:---|:---|:---|:---|
| `qwen` | 通义千问 (阿里云) | qwen-plus | https://dashscope.aliyuncs.com/api/v1 | ✅ 流式、✅ 工具调用、✅ 多模态 |
| `deepseek` | DeepSeek | deepseek-chat | https://api.deepseek.com/v1 | ✅ 流式、✅ 工具调用、✅ 推理模型 |
| `glm` | 智谱 GLM | glm-4 | https://open.bigmodel.cn/api/paas/v4 | ✅ 流式、✅ 工具调用、✅ 长上下文 |
| `wenxin` | 文心一言 (百度) | ernie-4.0 | https://aip.baidubce.com/rpc/2.0/ai_custom/v1 | ✅ 流式、✅ 工具调用 |
| `spark` | 讯飞星火 | spark-v3.5 | wss://spark-api.xf-yun.com/v3.5/chat | ✅ 流式、✅ 工具调用 |
| `baichuan` | 百川 | Baichuan2-Turbo | https://api.baichuan-ai.com/v1 | ✅ 流式、✅ 工具调用 |
| `minimax` | MiniMax | abab5.5-chat | https://api.minimax.chat/v1 | ✅ 流式、✅ 工具调用、✅ 语音合成 |
| `moonshot` | Moonshot (Kimi) | moonshot-v1-8k | https://api.moonshot.cn/v1 | ✅ 流式、✅ 长文本 |
| `doubao` | 豆包 (字节) | doubao-pro-4k | https://ark.cn-beijing.volces.com/api/v3 | ✅ 流式、✅ 工具调用 |

### 国际模型

| Provider ID | 提供商 | 默认模型 | API 地址 | 特性 |
|:---|:---|:---|:---|:---|
| `openai` | OpenAI | gpt-4o | https://api.openai.com/v1 | ✅ 流式、✅ 工具调用、✅ 多模态 |
| `azure` | Azure OpenAI | gpt-4o | Azure Endpoint | ✅ 流式、✅ 工具调用、✅ 企业安全 |
| `anthropic` | Anthropic (Claude) | claude-3-opus | https://api.anthropic.com/v1 | ✅ 流式、✅ 工具调用、✅ 长上下文 |
| `google` | Google (Gemini) | gemini-pro | https://generativelanguage.googleapis.com/v1 | ✅ 流式、✅ 多模态 |
| `cohere` | Cohere | command-r-plus | https://api.cohere.ai/v1 | ✅ 流式、✅ RAG优化 |

### 本地部署

| Provider ID | 描述 | API 格式 | 适用场景 |
|:---|:---|:---|:---|
| `local` | vLLM/Ollama | OpenAI 兼容 | 私有化部署、数据安全 |
| `triton` | NVIDIA Triton | gRPC/HTTP | GPU 推理加速、批量处理 |

---

## 配置方式

### 环境变量配置

```bash
# LLM 提供商选择
CGBASE_AI_LLM_PROVIDER=qwen

# API 密钥
CGBASE_AI_LLM_API_KEY=your_api_key_here

# API 地址（可选，使用默认值）
CGBASE_AI_LLM_BASE_URL=https://dashscope.aliyuncs.com/api/v1
```

### 多提供商配置

支持同时配置多个提供商，运行时动态切换：

```bash
# 通义千问
CGBASE_AI_QWEN_API_KEY=sk-xxx
CGBASE_AI_QWEN_BASE_URL=https://dashscope.aliyuncs.com/api/v1

# DeepSeek
CGBASE_AI_DEEPSEEK_API_KEY=sk-xxx
CGBASE_AI_DEEPSEEK_BASE_URL=https://api.deepseek.com/v1

# 智谱 GLM
CGBASE_AI_GLM_API_KEY=xxx.xxx
CGBASE_AI_GLM_BASE_URL=https://open.bigmodel.cn/api/paas/v4

# OpenAI
CGBASE_AI_OPENAI_API_KEY=sk-xxx
CGBASE_AI_OPENAI_BASE_URL=https://api.openai.com/v1

# 本地模型
CGBASE_AI_LOCAL_BASE_URL=http://localhost:8000/v1
```

---

## API 使用示例

### Python SDK

```python
from cgbase_ai.llm.models import ChatMessage, ChatRequest, LLMProvider, MessageRole
from cgbase_ai.llm.providers.base import LLMGateway

# 创建网关实例
gateway = LLMGateway()

# 构建请求
request = ChatRequest(
    messages=[
        ChatMessage(role=MessageRole.SYSTEM, content="你是一个专业的政务助手。"),
        ChatMessage(role=MessageRole.USER, content="请解释一下碳中和的概念。"),
    ],
    model="qwen-plus",
    temperature=0.7,
    max_tokens=2000,
)

# 使用默认提供商
response = await gateway.chat(request)

# 指定提供商
response = await gateway.chat(request, provider=LLMProvider.DEEPSEEK)

# 切换默认提供商
gateway.set_default_provider(LLMProvider.OPENAI)
```

### REST API

```bash
# 聊天接口
curl -X POST http://localhost:8001/api/v1/llm/chat \
  -H "Content-Type: application/json" \
  -d '{
    "messages": [
      {"role": "user", "content": "你好"}
    ],
    "model": "qwen-plus",
    "temperature": 0.7
  }'

# 查看可用提供商
curl http://localhost:8001/api/v1/llm/providers

# 设置默认提供商
curl -X POST http://localhost:8001/api/v1/llm/providers/default \
  -H "Content-Type: application/json" \
  -d '"deepseek"'
```

---

## 切换策略

### 1. 环境变量切换

适用于部署时确定，修改 `.env` 文件：

```bash
# 切换到 DeepSeek
CGBASE_AI_LLM_PROVIDER=deepseek
CGBASE_AI_LLM_API_KEY=your_deepseek_key
```

### 2. API 动态切换

适用于运行时切换，无需重启服务：

```bash
# 设置默认提供商
POST /api/v1/llm/providers/default
{
  "provider": "openai"
}
```

### 3. 请求级指定

适用于单次请求指定提供商：

```python
# 请求时指定
response = await gateway.chat(request, provider=LLMProvider.GLM)
```

---

## 模型能力对比

| 提供商 | 上下文长度 | 工具调用 | 流式输出 | 多模态 | 推荐场景 |
|:---|:---|:---|:---|:---|:---|
| 通义千问 | 128K | ✅ | ✅ | ✅ | 通用、政务文档 |
| DeepSeek | 64K | ✅ | ✅ | ❌ | 推理、代码生成 |
| GLM-4 | 128K | ✅ | ✅ | ✅ | 长文本、知识问答 |
| OpenAI | 128K | ✅ | ✅ | ✅ | 通用、国际业务 |
| Claude | 200K | ✅ | ✅ | ✅ | 长文本分析、代码 |
| 本地模型 | 可配置 | ✅ | ✅ | 取决于模型 | 私有化、数据安全 |

---

## 错误处理

所有 Provider 实现统一的错误处理：

```python
from cgbase_ai.llm.models import ChatResponse

# 错误响应格式
response = ChatResponse(
    request_id="xxx",
    provider=LLMProvider.QWEN,
    model="qwen-plus",
    message=ChatMessage(
        role=MessageRole.ASSISTANT,
        content="调用失败: API key 无效"
    ),
    usage={},
    latency_ms=0,
)
```

---

## 成本追踪

```python
from cgbase_ai.llm.models import CostTracker

# 自动追踪 API 调用成本
tracker = CostTracker(provider=LLMProvider.QWEN)
# 每次请求自动记录 prompt_tokens, completion_tokens, cost
```

---

## 最佳实践

1. **生产环境**：使用本地模型或国产模型，确保数据安全
2. **开发测试**：使用 DeepSeek 等性价比高的模型
3. **国际业务**：使用 OpenAI 或 Claude
4. **长文本处理**：优先选择 Claude、GLM-4
5. **推理任务**：优先选择 DeepSeek-R1

---

## 扩展新 Provider

参考 `QwenProvider` 实现，继承 `BaseLLMProvider`：

```python
from cgbase_ai.llm.providers.base import BaseLLMProvider
from cgbase_ai.llm.models import ChatRequest, ChatResponse, ModelConfig, LLMProvider

class NewProvider(BaseLLMProvider):
    def __init__(self, config: ModelConfig = None):
        # 初始化配置
        super().__init__(config)

    async def chat(self, request: ChatRequest) -> ChatResponse:
        # 实现 chat 接口
        pass

    async def stream_chat(self, request: ChatRequest):
        # 实现流式输出
        pass
```