package com.cgbase.base;

import org.springframework.boot.SpringApplication;
import org.springframework.boot.autoconfigure.SpringBootApplication;
import org.springframework.scheduling.annotation.EnableAsync;
import org.springframework.scheduling.annotation.EnableScheduling;

/**
 * CGBase Java 企业业务中枢引擎
 *
 * <p>政务和企业最复杂的业务逻辑铁三角，数据一致性、流程合规性的唯一兜底者。</p>
 *
 * <h2>功能模块</h2>
 *
 * <table>
 *   <tr><th>模块</th><th>功能</th><th>任务编号</th></tr>
 *   <tr><td>cg-base</td><td>基础模块</td><td>JV-00</td></tr>
 *   <tr><td>cg-modeler</td><td>可视化动态数据模型</td><td>JV-01</td></tr>
 *   <tr><td>cg-workflow</td><td>BPMN 流程引擎</td><td>JV-02~05</td></tr>
 *   <tr><td>cg-rules</td><td>Drools 规则引擎</td><td>JV-06~07</td></tr>
 *   <tr><td>cg-automation</td><td>自动化触发器与编排</td><td>JV-08~09</td></tr>
 *   <tr><td>cg-permission</td><td>RBAC+ABAC 权限</td><td>JV-10~11</td></tr>
 *   <tr><td>cg-human-loop</td><td>Human-in-the-loop 机制</td><td>JV-12</td></tr>
 * </table>
 *
 * <h2>性能指标</h2>
 *
 * <table>
 *   <tr><th>指标</th><th>目标</th></tr>
 *   <tr><td>表单提交延迟</td><td>≤ 300ms</td></tr>
 *   <tr><td>流程启动延迟</td><td>≤ 500ms</td></tr>
 *   <tr><td>权限判断延迟</td><td>≤ 10ms</td></tr>
 *   <tr><td>规则执行延迟</td><td>≤ 50ms</td></tr>
 * </table>
 *
 * <h2>信创适配</h2>
 *
 * <p>支持鲲鹏、飞腾、海光、龙芯架构，支持达梦、人大金仓数据库。</p>
 *
 * @author CGBase Team
 * @since 0.1.0
 */
@SpringBootApplication(scanBasePackages = "com.cgbase")
@EnableAsync
@EnableScheduling
public class CgBaseApplication {

    /**
     * 引擎版本
     */
    public static final String VERSION = "0.1.0";

    /**
     * 引擎名称
     */
    public static final String ENGINE_NAME = "CGBase Java Biz Engine";

    public static void main(String[] args) {
        SpringApplication application = new SpringApplication(CgBaseApplication.class);
        application.run(args);

        System.out.println("""
                
                ╔══════════════════════════════════════════════════╗
                ║           CGBase Java Biz Engine                 ║
                ║           企业业务中枢引擎                        ║
                ║           Version: %s                              ║
                ╚══════════════════════════════════════════════════╝
                """.formatted(VERSION));
    }
}
