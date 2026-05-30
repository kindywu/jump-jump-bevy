# Jump-Jump Bevy 实现设计文档

**日期**: 2026-05-30
**参考项目**: C:\ws\game\jump-jump (Bevy 0.18 实现)
**目标**: 在 C:\ws\game\jump-jump-bevy 用 Bevy 0.18 重新实现微信跳一跳游戏

---

## 1. 游戏概述

微信跳一跳 3D 克隆。玩家按住鼠标蓄力，松开后角色跳到下一个平台。精准落地得分，落空则游戏结束。

## 2. 架构

### 2.1 模块划分 (5 文件)

```
src/
├── main.rs      # App 入口、状态机、系统调度
├── camera.rs    # 3D 相机、方向光、地面、相机跟随
├── player.rs    # 角色实体、蓄力、跳跃、摔落、粒子特效
├── platform.rs  # 平台生成、Box/Cylinder 形状、碰撞检测
└── ui.rs        # GameState 枚举、菜单 UI、分数板、飘分效果、音效
```

### 2.2 游戏状态机

```
MainMenu ──(点击开始)──▶ Playing ──(落空)──▶ GameOver
   ▲                        │                    │
   │                        │                    │
   └────(返回主页)──────────┘◀──(重新开始)───────┘
```

- **MainMenu**: 标题图 + 开始按钮
- **Playing**: 核心循环 — 蓄力 → 跳跃 → 平台生成 → 相机跟随 → 分数
- **GameOver**: 游戏结束菜单、重新开始/返回主页按钮

## 3. 资源 (Resource)

| 资源 | 类型 | 用途 |
|------|------|------|
| `CameraMoveState` | Resource | 相机平滑跟随的步长和位置缓存 |
| `Score(u32)` | Resource | 当前分数 |
| `Accumulator(Option<Instant>)` | Resource | 蓄力开始时间 |
| `JumpState` | Resource | 跳跃起止位置、动画时长、完成状态 |
| `FallState` | Resource | 摔落位置、类型(直落/倾斜)、完成状态 |
| `PrepareJumpTimer` | Resource | 防止进入 Playing 立即跳跃的计时器 |
| `ScoreUpQueue(Vec<ScoreUpEvent>)` | Resource | 飘分事件队列 |
| `GameSounds` | Resource | 音效 Handle 集合 |
| `GenerateAccumulationParticleEffectTimer` | Resource | 蓄力粒子特效生成间隔 |

## 4. 组件 (Component)

| 组件 | 标记实体 |
|------|---------|
| `Player` | 玩家角色 |
| `CurrentPlatform` | 当前站立平台 |
| `NextPlatform` | 下一个目标平台 |
| `PlatformShape` | 平台形状枚举 (Box/Cylinder) + 碰撞方法 |
| `Scoreboard` | 分数 UI 文本 |
| `ScoreUpEffect(Vec3)` | 飘分 "+1" UI 元素，含 3D 世界坐标 |
| `MenuButtonAction` | 按钮动作枚举 |
| `OnMainMenuScreen` / `OnGameOverMenuScreen` | 菜单屏幕标记(用于批量清理) |
| `AccumulationSound` | 蓄力音效标记(用于暂停) |

## 5. 系统 (System) 调度

### 5.1 Startup
- `setup_camera` — 方向光 + 3D 相机
- `setup_ground` — 大面积地面平面
- `setup_game_sounds` — 加载全部音效

### 5.2 OnEnter(MainMenu)
- `setup_main_menu` — 标题 + 开始按钮
- `clear_player` / `clear_platforms` / `despawn_scoreboard` — 清理

### 5.3 OnEnter(Playing)
- 清理上一局残留
- `setup_first_platform` → `setup_player` → `setup_scoreboard`
- `reset_score` / `reset_prepare_jump_timer`

### 5.4 Update(Playing)
- `prepare_jump` — 计时器 tick
- `generate_next_platform` — 不存在 NextPlatform 时随机生成
- `player_jump` — 鼠标按下=蓄力开始，松开=执行跳跃
- `animate_jump` — 弧形跳跃动画(绕中点旋转)
- `animate_fall` — 摔落动画(直落或倾斜后下坠)
- `animate_player_accumulation` — 角色压缩变形
- `animate_platform_accumulation` — 平台压缩变形 (after player_jump)
- `move_camera` — 相机平滑跟随
- `update_scoreboard` — 分数文本更新
- `spawn_score_up_effect` — 生成飘分 UI
- `sync_score_up_effect` — 3D→2D 投影同步
- `shift_score_up_effect` — 上移 + 淡出
- `animate_accumulation_particle_effect` — Hanabi 粒子 (非 WASM)

### 5.5 Update(MainMenu / GameOver)
- `click_button` — 检测按钮点击并切换状态

### 5.6 OnExit
- 批量清理对应屏幕标记的实体

## 6. 核心游戏逻辑

### 6.1 蓄力
- 鼠标按下 → 记录 `Instant` → 角色 X/Z 膨胀 Y 压缩，平台 Y 压缩 → 播放蓄力音效 (LOOP) → 生成粒子特效

### 6.2 跳跃
- 鼠标松开 → 计算蓄力时长 `elapsed` → 落点 = 当前位置 ± `3.0 * elapsed` (X 或 Z 方向随机) → 动画时长 = `max(elapsed/2, 0.5)`
- 动画：绕起止点中点旋转，圆弧轨迹，同时自身翻滚

### 6.3 落地判定
- `is_landed_on_platform`: 落点是否在平台边界内
  - Box: |dx| < 0.75 && |dz| < 0.75
  - Cylinder: |dx| < 0.75 && |dz| < 0.75
- `is_touched_player`: 落点是否擦边平台 (含角色半径)
  - Box: |dx| < 0.75 + 0.2 && |dz| < 0.75 + 0.2
  - Cylinder: |dx| < 0.75 + 0.2 && |dz| < 0.75 + 0.2

### 6.4 摔落
- 落空且未擦边 → `Straight` 直落
- 落空但擦边当前平台 → `Tilt` 向反方向倾斜后下坠
- 落空但擦边下一平台 → `Tilt` 向远离平台中心方向倾斜后下坠
- 摔落到底 (y < 0.5 或 < 0.2) → 切换 GameOver

### 6.5 平台生成
- NextPlatform 不存在时生成
- 随机距离 2.5~4.0，随机 X 或 -Z 方向
- 随机形状 Box/Cylinder，随机颜色

### 6.6 相机跟随
- 仅在跳跃和摔落完成时移动
- 检测玩家位移 → 重新计算 step (lerp 系数 0.05)
- 平滑移动到 `INITIAL_CAMERA_POS + player.translation`

## 7. 依赖

```toml
[dependencies]
bevy = { version = "0.18.1", features = ["mp3"] }
bevy_hanabi = "0.18.0"
rand = "0.10.1"
```

## 8. 资源文件

从源项目拷贝（排除 background.jpg）：
```
assets/
├── fonts/num.ttf
├── sounds/{start,accumulation,fall,success}.mp3
└── texture/{btn_back,btn_home,btn_restart,btn_start,player,title}.png
```

## 9. 平台支持

- 仅桌面平台 (Windows/macOS/Linux)：完整功能含 Hanabi 粒子特效
- 不支持 WASM

## 10. 相比源项目的改进

以下 3 个源项目 TODO 将在本实现中修复：

1. **阴影**: 方向光 `shadows_enabled: true` 已设置，Bevy 0.18 默认即开即用，无需额外配置
2. **平台回弹**: 蓄力结束后平台 scale 从压缩状态平滑 lerp 回 `Vec3::ONE`，而非瞬间弹回
3. **蓄力时角色与平台接触**: 角色 Y 轴压缩时同步下调 Y 位置，保持底部与平台表面贴合
