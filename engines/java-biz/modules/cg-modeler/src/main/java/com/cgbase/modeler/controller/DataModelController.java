package com.cgbase.modeler.controller;

import com.cgbase.common.response.ApiResponse;
import com.cgbase.common.response.PageResponse;
import com.cgbase.modeler.entity.DataModel;
import com.cgbase.modeler.service.DataModelService;
import lombok.RequiredArgsConstructor;
import lombok.extern.slf4j.Slf4j;
import org.springframework.web.bind.annotation.*;

import jakarta.validation.Valid;
import java.util.List;

/**
 * 数据模型控制器
 *
 * <p>提供数据模型的 REST API 接口。</p>
 *
 * <h2>API 列表</h2>
 *
 * <table>
 *   <tr><th>方法</th><th>路径</th><th>说明</th></tr>
 *   <tr><td>POST</td><td>/modeler/models</td><td>创建模型</td></tr>
 *   <tr><td>PUT</td><td>/modeler/models/{id}</td><td>更新模型</td></tr>
 *   <tr><td>DELETE</td><td>/modeler/models/{id}</td><td>删除模型</td></tr>
 *   <tr><td>GET</td><td>/modeler/models/{id}</td><td>获取模型</td></tr>
 *   <tr><td>GET</td><td>/modeler/models</td><td>列出模型</td></tr>
 *   <tr><td>POST</td><td>/modeler/models/{id}/publish</td><td>发布模型</td></tr>
 *   <tr><td>POST</td><td>/modeler/models/{id}/archive</td><td>归档模型</td></tr>
 *   <tr><td>GET</td><td>/modeler/models/{id}/versions</td><td>版本历史</td></tr>
 *   <tr><td>POST</td><td>/modeler/models/{id}/rollback</td><td>版本回滚</td></tr>
 *   <tr><td>GET</td><td>/modeler/models/{id}/export</td><td>导出模型</td></tr>
 *   <tr><td>POST</td><td>/modeler/models/import</td><td>导入模型</td></tr>
 * </table>
 *
 * @author CGBase Team
 * @since 0.1.0
 */
@Slf4j
@RestController
@RequestMapping("/modeler/models")
@RequiredArgsConstructor
public class DataModelController {

    private final DataModelService dataModelService;

    /**
     * 创建数据模型
     */
    @PostMapping
    public ApiResponse<Long> createModel(@Valid @RequestBody DataModel model) {
        log.info("创建数据模型: {}", model.getName());
        Long id = dataModelService.createModel(model);
        return ApiResponse.success(id);
    }

    /**
     * 更新数据模型
     */
    @PutMapping("/{id}")
    public ApiResponse<Void> updateModel(
            @PathVariable Long id,
            @Valid @RequestBody DataModel model) {
        log.info("更新数据模型: id={}", id);
        dataModelService.updateModel(id, model);
        return ApiResponse.success();
    }

    /**
     * 删除数据模型
     */
    @DeleteMapping("/{id}")
    public ApiResponse<Void> deleteModel(@PathVariable Long id) {
        log.info("删除数据模型: id={}", id);
        dataModelService.deleteModel(id);
        return ApiResponse.success();
    }

    /**
     * 获取数据模型
     */
    @GetMapping("/{id}")
    public ApiResponse<DataModel> getModel(@PathVariable Long id) {
        DataModel model = dataModelService.getModel(id);
        return ApiResponse.success(model);
    }

    /**
     * 根据编码获取数据模型
     */
    @GetMapping("/code/{code}")
    public ApiResponse<DataModel> getModelByCode(@PathVariable String code) {
        DataModel model = dataModelService.getModelByCode(code);
        return ApiResponse.success(model);
    }

    /**
     * 列出所有数据模型
     */
    @GetMapping
    public ApiResponse<List<DataModel>> listModels() {
        List<DataModel> models = dataModelService.listModels();
        return ApiResponse.success(models);
    }

    /**
     * 发布模型
     */
    @PostMapping("/{id}/publish")
    public ApiResponse<Void> publishModel(@PathVariable Long id) {
        log.info("发布数据模型: id={}", id);
        dataModelService.publishModel(id);
        return ApiResponse.success();
    }

    /**
     * 归档模型
     */
    @PostMapping("/{id}/archive")
    public ApiResponse<Void> archiveModel(@PathVariable Long id) {
        log.info("归档数据模型: id={}", id);
        dataModelService.archiveModel(id);
        return ApiResponse.success();
    }

    /**
     * 获取模型版本历史
     */
    @GetMapping("/{id}/versions")
    public ApiResponse<List<DataModel>> getModelVersions(@PathVariable Long id) {
        List<DataModel> versions = dataModelService.getModelVersions(id);
        return ApiResponse.success(versions);
    }

    /**
     * 回滚到指定版本
     */
    @PostMapping("/{id}/rollback")
    public ApiResponse<Void> rollbackToVersion(
            @PathVariable Long id,
            @RequestParam Integer version) {
        log.info("回滚数据模型: id={}, version={}", id, version);
        dataModelService.rollbackToVersion(id, version);
        return ApiResponse.success();
    }

    /**
     * 导出模型 (JSON)
     */
    @GetMapping("/{id}/export")
    public ApiResponse<String> exportModel(@PathVariable Long id) {
        String json = dataModelService.exportModel(id);
        return ApiResponse.success(json);
    }

    /**
     * 导入模型 (JSON)
     */
    @PostMapping("/import")
    public ApiResponse<Long> importModel(@RequestBody String json) {
        log.info("导入数据模型");
        Long id = dataModelService.importModel(json);
        return ApiResponse.success(id);
    }
}
