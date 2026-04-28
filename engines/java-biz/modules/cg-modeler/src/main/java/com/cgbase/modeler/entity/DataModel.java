package com.cgbase.modeler.entity;

import com.baomidou.mybatisplus.annotation.*;
import lombok.Data;
import lombok.Builder;
import lombok.NoArgsConstructor;
import lombok.AllArgsConstructor;

import java.io.Serializable;
import java.time.LocalDateTime;

/**
 * 数据模型实体 (对应数据库表)
 *
 * <p>表示一个业务对象（表）的元数据。</p>
 *
 * <h2>字段说明</h2>
 *
 * <table>
 *   <tr><th>字段</th><th>类型</th><th>说明</th></tr>
 *   <tr><td>id</td><td>Long</td><td>主键 ID (雪花算法)</td></tr>
 *   <tr><td>name</td><td>String</td><td>模型名称 (如: 企业档案)</td></tr>
 *   <tr><td>code</td><td>String</td><td>模型编码 (如: enterprise)</td></tr>
 *   <tr><td>tableName</td><td>String</td><td>物理表名</td></tr>
 *   <tr><td>description</td><td>String</td><td>模型描述</td></tr>
 *   <tr><td>version</td><td>Integer</td><td>版本号</td></tr>
 *   <tr><td>status</td><td>Integer</td><td>状态 (0:草稿, 1:已发布, 2:已归档)</td></tr>
 *   <tr><td>fields</td><td>String (JSON)</td><td>字段定义列表</td></tr>
 * </table>
 *
 * @author CGBase Team
 * @since 0.1.0
 */
@Data
@Builder
@NoArgsConstructor
@AllArgsConstructor
@TableName("cg_data_model")
public class DataModel implements Serializable {

    private static final long serialVersionUID = 1L;

    /**
     * 主键 ID
     */
    @TableId(type = IdType.ASSIGN_ID)
    private Long id;

    /**
     * 模型名称
     */
    private String name;

    /**
     * 模型编码
     */
    private String code;

    /**
     * 物理表名
     */
    private String tableName;

    /**
     * 模型描述
     */
    private String description;

    /**
     * 版本号
     */
    @Version
    private Integer version;

    /**
     * 状态 (0:草稿, 1:已发布, 2:已归档)
     */
    private Integer status;

    /**
     * 字段定义 (JSON 格式)
     */
    private String fields;

    /**
     * 关联关系定义 (JSON 格式)
     */
    private String relations;

    /**
     * 创建人
     */
    @TableField(fill = FieldFill.INSERT)
    private String createdBy;

    /**
     * 创建时间
     */
    @TableField(fill = FieldFill.INSERT)
    private LocalDateTime createdTime;

    /**
     * 更新人
     */
    @TableField(fill = FieldFill.INSERT_UPDATE)
    private String updatedBy;

    /**
     * 更新时间
     */
    @TableField(fill = FieldFill.INSERT_UPDATE)
    private LocalDateTime updatedTime;

    /**
     * 逻辑删除标记
     */
    @TableLogic
    private Integer deleted;
}
