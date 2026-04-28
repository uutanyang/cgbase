package com.cgbase.modeler.service;

import com.baomidou.mybatisplus.extension.service.IService;
import com.cgbase.modeler.entity.DataModel;

import java.util.List;

/**
 * 数据模型服务接口
 *
 * <p>提供数据模型的 CRUD、版本管理、导入导出等功能。</p>
 *
 * @author CGBase Team
 * @since 0.1.0
 */
public interface DataModelService extends IService<DataModel> {

    /**
     * 创建数据模型
     *
     * @param model 模型定义
     * @return 模型 ID
     */
    Long createModel(DataModel model);

    /**
     * 更新数据模型
     *
     * @param id    模型 ID
     * @param model 模型定义
     */
    void updateModel(Long id, DataModel model);

    /**
     * 删除数据模型
     *
     * @param id 模型 ID
     */
    void deleteModel(Long id);

    /**
     * 获取数据模型
     *
     * @param id 模型 ID
     * @return 模型定义
     */
    DataModel getModel(Long id);

    /**
     * 根据编码获取数据模型
     *
     * @param code 模型编码
     * @return 模型定义
     */
    DataModel getModelByCode(String code);

    /**
     * 列出所有数据模型
     *
     * @return 模型列表
     */
    List<DataModel> listModels();

    /**
     * 发布模型
     *
     * @param id 模型 ID
     */
    void publishModel(Long id);

    /**
     * 归档模型
     *
     * @param id 模型 ID
     */
    void archiveModel(Long id);

    /**
     * 获取模型版本历史
     *
     * @param id 模型 ID
     * @return 版本列表
     */
    List<DataModel> getModelVersions(Long id);

    /**
     * 回滚到指定版本
     *
     * @param id       模型 ID
     * @param version  目标版本号
     */
    void rollbackToVersion(Long id, Integer version);

    /**
     * 导出模型 (JSON)
     *
     * @param id 模型 ID
     * @return JSON 字符串
     */
    String exportModel(Long id);

    /**
     * 导入模型 (JSON)
     *
     * @param json JSON 字符串
     * @return 模型 ID
     */
    Long importModel(String json);
}
