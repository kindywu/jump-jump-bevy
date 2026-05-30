# 🎮 Jump-Jump Bevy 学习指南

> **适用读者**: 零基础小白，对 Rust 或游戏开发有兴趣，想通过一个真实项目入门 Bevy 游戏引擎。

---

## 📖 目录

1. [项目简介](#1-项目简介)
2. [准备工作：搭建开发环境](#2-准备工作搭建开发环境)
3. [Rust 极简入门（够用就行）](#3-rust-极简入门够用就行)
4. [项目结构总览](#4-项目结构总览)
5. [快速开始：跑起来！](#5-快速开始跑起来)
6. [核心概念入门](#6-核心概念入门)
7. [逐模块详解](#7-逐模块详解)
8. [代码阅读路线图](#8-代码阅读路线图)
9. [游戏流程全景图](#9-游戏流程全景图)
10. [动手实践：试试修改游戏](#10-动手实践试试修改游戏)
11. [常见问题排查](#11-常见问题排查)
12. [进阶学习资源](#12-进阶学习资源)

---

## 1. 项目简介

### 1.1 这是什么游戏？

这是一个 **微信"跳一跳"的 3D 克隆版**。你可能玩过微信里的"跳一跳"——一个小人在方块上跳跃，按住屏幕蓄力，松开后跳到下一个方块。这个项目用 Rust 语言和 Bevy 游戏引擎在电脑上复刻了这个游戏。

### 1.2 游戏怎么玩？

```
┌──────────────────────────────────────────┐
│                                          │
│    🎯 操作方式：                          │
│                                          │
│    ① 鼠标左键按住不放 → 开始蓄力          │
│       （角色会被压扁，平台也会压缩）        │
│                                          │
│    ② 松开鼠标左键 → 角色跳出              │
│       （按住越久跳得越远）                 │
│                                          │
│    ③ 落在平台上 → +1分，继续游戏           │
│    ④ 落空 → 游戏结束，可重新开始           │
│                                          │
└──────────────────────────────────────────┘
```

### 1.3 技术栈一览

| 技术 | 版本 | 作用 |
|------|------|------|
| **Rust** | 2024 Edition | 编程语言 |
| **Bevy** | 0.18.1 | 游戏引擎（ECS 架构） |
| **bevy_hanabi** | 0.18.0 | 粒子特效（蓄力时的火花） |
| **rand** | 0.10.1 | 随机数（随机平台位置/形状/颜色） |

---

## 2. 准备工作：搭建开发环境

### 2.1 安装 Rust

第一步是安装 Rust 编程语言。打开终端（Windows 用户打开 PowerShell 或 CMD），输入：

```bash
# 这条命令会下载并安装 Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

如果你是 Windows 用户，也可以直接去 [rustup.rs](https://rustup.rs) 下载安装包 `.exe` 文件，双击运行即可。

安装完成后，验证一下：

```bash
rustc --version    # 应该显示类似 rustc 1.xx.x 的信息
cargo --version    # 应该显示类似 cargo 1.xx.x 的信息
```

> **💡 小贴士**: `rustc` 是 Rust 编译器，`cargo` 是 Rust 的项目管理工具（类似 Node.js 的 npm）。

### 2.2 克隆项目

```bash
# 进入你想放项目的目录
cd C:\ws\game

# 如果项目已在本地，直接进入即可
cd jump-jump-bevy
```

### 2.3 编译项目

第一次编译会下载所有依赖（比较慢，需要几分钟），之后就会快很多：

```bash
cargo build
```

如果看到类似 `Finished` 的输出，说明编译成功！

> **⚠️ 注意**: Windows 用户如果遇到链接错误，可能需要安装 [Visual Studio Build Tools](https://visualstudio.microsoft.com/downloads/#build-tools-for-visual-studio-2022) 或者安装 `Desktop development with C++` 工作负载。

---

## 3. Rust 极简入门（够用就行）

如果你是 Rust 零基础，别慌！这里只介绍本项目用到的语法，10 分钟够用。

### 3.1 变量和类型

```rust
// let 定义变量（默认不可变）
let score = 0;

// let mut 定义可变变量
let mut score = 0;
score = 5;  // ✅ 可以改

// 基本类型
let x: f32 = 3.14;       // 32位浮点数
let n: u32 = 42;         // 无符号32位整数
let flag: bool = true;   // 布尔值
```

### 3.2 结构体（struct）

结构体就是把相关的数据打包在一起：

```rust
// 定义一个结构体
struct Player {
    name: String,
    health: i32,
    position: (f32, f32, f32),
}

// 创建实例
let player = Player {
    name: String::from("小明"),
    health: 100,
    position: (0.0, 1.5, 0.0),
};

// 访问字段
println!("血量: {}", player.health);
```

在本项目中，大量使用**元组结构体**（没有字段名的结构体）：

```rust
pub struct Score(pub u32);                  // 分数，只有一个数字
pub struct Accumulator(pub Option<Instant>); // 蓄力计时器
```

`Score(5)` 就代表当前分数是 5。`Score` 是类型名，括号里是值。

### 3.3 枚举（enum）

枚举表示"从几个选项中选一个"：

```rust
// 游戏状态：三种情况之一
pub enum GameState {
    MainMenu,
    Playing,
    GameOver,
}

// 平台形状：两种之一
pub enum PlatformShape {
    Box,
    Cylinder,
}

// 带数据的枚举
pub enum FallType {
    Straight,        // 直落（无额外数据）
    Tilt(Vec3),      // 倾斜掉落（带方向向量）
}
```

### 3.4 Option — Rust 的"空值"

Rust 没有 `null`，而是用 `Option` 表示"可能有值，也可能没有"：

```rust
// Option<i32> 有两种可能：
//   Some(42) → 有值 42
//   None     → 没值（相当于 null）

let accumulator: Option<Instant> = None;  // 还没开始蓄力
accumulator = Some(Instant::now());       // 开始蓄力，记录时间

// 检查是否有值
if accumulator.is_some() {
    println!("正在蓄力！");
}
```

本项目中 `Accumulator(pub Option<Instant>)` 就是用 Option 来表示"是否在蓄力"。

### 3.5 match — 多分支判断

```rust
match game_state {
    GameState::MainMenu => { /* 显示主菜单 */ }
    GameState::Playing  => { /* 处理游戏逻辑 */ }
    GameState::GameOver => { /* 显示结算界面 */ }
}

// 对 Option 的常见用法
match accumulator.0 {
    Some(_) => { /* 正在蓄力，做点什么 */ }
    None    => { /* 没在蓄力，恢复原状 */ }
}
```

### 3.6 impl — 给类型添加方法

```rust
struct Rectangle { width: f32, height: f32 }

impl Rectangle {
    // 方法：计算面积
    fn area(&self) -> f32 {
        self.width * self.height
    }

    // 关联函数（类似静态方法）：创建正方形
    fn square(size: f32) -> Self {
        Rectangle { width: size, height: size }
    }
}

let r = Rectangle::square(5.0);
println!("面积: {}", r.area());  // 输出: 面积: 25
```

### 3.7 常用的派生宏（derive）

`#[derive(...)]` 让编译器自动帮你生成代码：

```rust
#[derive(Debug)]       // 可以用 {:?} 打印调试信息
#[derive(Clone)]       // 可以复制
#[derive(Default)]     // 自动生成默认值
#[derive(Resource)]    // Bevy 专用：标记为全局资源
#[derive(Component)]   // Bevy 专用：标记为组件
```

本项目中最常见的组合：

```rust
#[derive(Debug, Resource)]           // 资源
#[derive(Debug, Component)]          // 组件
#[derive(Debug, Clone, Eq, PartialEq, Hash, Default, States)]  // 状态
```

### 3.8 引用（&）和可变引用（&mut）

```rust
let mut score = Score(0);

let a = &score;        // 不可变引用（只读）
let b = &mut score;    // 可变引用（可修改）— 同时只能有一个

// Bevy 系统函数中的常见模式：
fn my_system(
    score: Res<Score>,              // 只读资源（类似 &score）
    mut score: ResMut<Score>,       // 可写资源（类似 &mut score）
    q_player: Query<&Transform, With<Player>>,  // 查询只读组件
    mut q_player: Query<&mut Transform, With<Player>>, // 查询可写组件
) { ... }
```

### 3.9 本项目 Rust 语法速查表

| 语法 | 含义 | 本项目示例 |
|------|------|-----------|
| `let x = ...` | 定义不可变变量 | `let player = q_player.single().unwrap()` |
| `let mut x = ...` | 定义可变变量 | `let mut app = App::new()` |
| `Struct { field: val }` | 创建结构体 | `Transform::from_translation(pos)` |
| `Enum::Variant` | 枚举的某个选项 | `GameState::Playing` |
| `match x { ... }` | 模式匹配 | `match platform_shape { Box => ..., Cylinder => ... }` |
| `x.unwrap()` | 提取 Option/Result 的值（危险，但游戏代码常用） | `q_player.single().unwrap()` |
| `&x` / `&mut x` | 引用 / 可变引用 | Query 参数 |
| `Vec3::new(x, y, z)` | 创建三维向量 | `Vec3::new(0.0, 1.5, 0.0)` |
| `\|x\| x + 1` | 闭包（匿名函数） | `.with_children(\|parent\| { ... })` |
| `use module::Type` | 导入其他模块的类型 | `use bevy::prelude::*` |

> **💡 小贴士**: 看不懂的语法先跳过，照着例子改就行。写着写着就懂了！

---

## 4. 项目结构总览

```
jump-jump-bevy/
├── Cargo.toml              ← 项目配置文件（依赖、项目名等）
├── Cargo.lock              ← 依赖版本锁定文件（自动生成，不用管）
├── assets/                 ← 游戏资源文件夹
│   ├── fonts/
│   │   └── num.ttf         ← 分数显示用的字体
│   ├── sounds/
│   │   ├── start.mp3       ← 开始音效
│   │   ├── accumulation.mp3← 蓄力音效
│   │   ├── fall.mp3        ← 掉落音效
│   │   └── success.mp3     ← 成功落地音效
│   └── texture/
│       ├── title.png       ← 标题图片
│       ├── btn_start.png   ← 开始按钮
│       ├── btn_restart.png ← 重新开始按钮
│       ├── btn_home.png    ← 主页按钮
│       ├── btn_back.png    ← 返回按钮
│       └── player.png      ← 玩家贴图（目前未使用）
├── src/                    ← 源代码文件夹
│   ├── main.rs             ← 程序入口，游戏状态机，系统调度
│   ├── camera.rs           ← 3D 相机、光照、地面、相机跟随
│   ├── player.rs           ← 玩家角色：蓄力、跳跃、掉落、粒子特效
│   ├── platform.rs         ← 平台生成、形状、碰撞检测
│   └── ui.rs               ← 菜单界面、分数显示、音效管理
└── docs/                   ← 文档文件夹
    └── LEARNING_GUIDE.md   ← 你正在看的这份文档 📖
```

### 4.1 核心文件职责一览

| 文件 | 一句话总结 | 关键内容 |
|------|-----------|---------|
| `main.rs` | 游戏的总指挥部 | 状态机、系统注册 |
| `camera.rs` | 眼睛和太阳 | 3D 相机、方向光、地面 |
| `player.rs` | 游戏的主角 | 蓄力机制、跳跃动画、掉落动画 |
| `platform.rs` | 脚下的方块 | 平台生成、碰撞检测 |
| `ui.rs` | 屏幕上能看到的东西 | 菜单、按钮、分数、音效 |

---

## 5. 快速开始：跑起来！

### 5.1 运行游戏

```bash
cargo run
```

你会看到：
1. 一个窗口打开
2. 显示标题 "跳一跳" 和开始按钮
3. 点击开始后，出现一个粉色胶囊小人站在彩色方块上
4. 前面还有一个方块——那就是你的目标！

### 5.2 游戏状态机

游戏有三个状态，就像交通灯有三个颜色：

```
                点击"开始游戏"
    ┌──────┐ ──────────────────▶ ┌─────────┐
    │ 主菜单 │                    │  游戏中   │
    │MainMenu│ ◀─────────────── │ Playing  │
    └──────┘    点击"主页"        └────┬────┘
       ▲                              │
       │         点击"重新开始"         │ 落空（掉下去了）
       │                              ▼
       │                        ┌──────────┐
       └──────────────────────── │  游戏结束  │
          点击"主页"             │ GameOver  │
                                └──────────┘
```

这个状态机在代码中对应 `GameState` 枚举（`ui.rs` 第 7 行）：

```rust
pub enum GameState {
    MainMenu,   // 主菜单
    Playing,    // 游戏中
    GameOver,   // 游戏结束
}
```

---

## 6. 核心概念入门

在阅读代码之前，我们需要先了解 Bevy 的几个核心概念。如果这些概念暂时不太理解也没关系，看完后面的代码详解再回来看就会豁然开朗。

### 6.1 ECS 架构（Entity-Component-System）

Bevy 使用 **ECS 架构**，这是现代游戏引擎的主流设计模式。把它想象成一个乐高系统：

```
┌──────────────────────────────────────────────────┐
│                                                  │
│   Entity（实体）= 一个"东西"                       │
│   ┌──────────────────────────────────────────┐   │
│   │  就像乐高说明书上的编号，本身不包含任何数据     │   │
│   │  例如："玩家"、"平台#1"、"分数文本"           │   │
│   └──────────────────────────────────────────┘   │
│                                                  │
│   Component（组件）= 这个东西有什么"属性"          │
│   ┌──────────────────────────────────────────┐   │
│   │  就像乐高积木块，贴在实体上给它赋予数据        │   │
│   │  例如：位置(Transform)、形状(Mesh3d)、       │   │
│   │        颜色(MeshMaterial3d)                  │   │
│   └──────────────────────────────────────────┘   │
│                                                  │
│   System（系统）= 对实体做什么"操作"               │
│   ┌──────────────────────────────────────────┐   │
│   │  就像乐高的玩法规则，每一帧都在运行            │   │
│   │  例如："把所有 Platform 往下移动"、           │   │
│   │        "检测鼠标是否点击了按钮"               │   │
│   └──────────────────────────────────────────┘   │
│                                                  │
└──────────────────────────────────────────────────┘
```

#### 举个例子：游戏中的玩家

```rust
// 创建一个"玩家"实体，给它贴上 4 个组件：
commands.spawn((
    Mesh3d(...),           // 组件1：3D 模型（胶囊形状）
    MeshMaterial3d(...),   // 组件2：材质颜色（粉色）
    Transform(...),        // 组件3：位置（在坐标 (0, 1.5, 0) 处）
    Player,                // 组件4：Player 标记（"我是玩家！"）
));
```

`Player` 组件本身是空的——它不包含任何数据，只是一个**标记**，用来告诉系统"这个实体是玩家"。就像给东西贴了一个标签。

### 6.2 Resource（资源）

资源是**全局唯一的共享数据**，不属于任何特定实体。比如：

| 资源 | 说明 |
|------|------|
| `Score(5)` | 当前分数是 5 分，全局只有一个 |
| `JumpState` | 当前跳跃的状态（从哪跳到哪、完成了没） |
| `GameSounds` | 所有音效文件的句柄集合 |

### 6.3 System（系统）

系统是**每帧执行的函数**。Bevy 的游戏循环是这样的：

```
┌─────────────────────────────────────────┐
│          每一帧（每秒约 60 帧）           │
│                                         │
│  ① 读取输入（鼠标、键盘）                 │
│  ② 运行所有 Update 系统                  │
│  ③ 检测碰撞                             │
│  ④ 渲染画面到屏幕                        │
│  ⑤ 回到 ①                               │
└─────────────────────────────────────────┘
```

你可以决定系统在什么条件下运行。比如：

```rust
// 这个系统只在 Playing 状态下运行
.add_systems(Update, (player_jump,).run_if(in_state(GameState::Playing)))

// 这个系统只在进入 MainMenu 状态时运行一次
.add_systems(OnEnter(GameState::MainMenu), (setup_main_menu,))
```

### 6.4 Query（查询）

系统通过 Query 来获取它需要的实体和组件。Query 就像一个过滤器：

```rust
// "给我所有带有 Player 标记的实体的 Transform"
fn my_system(q_player: Query<&Transform, With<Player>>) {
    for transform in &q_player {
        println!("玩家位置: {}", transform.translation);
    }
}
```

---

## 7. 逐模块详解

### 7.1 `main.rs` — 游戏的总指挥部

这是整个游戏的入口文件。它做了三件事：
1. 声明用了哪些模块
2. 注册所有资源和系统
3. 启动游戏

```rust
fn main() {
    let mut app = App::new();             // ① 创建一个 Bevy 应用
    app.add_plugins(DefaultPlugins);       // ② 加载默认插件（窗口、渲染等）
    app.add_plugins(HanabiPlugin);         // ③ 加载粒子特效插件

    // ④ 初始化所有资源（全局数据）
    app.init_state::<GameState>()          // 游戏状态机
        .insert_resource(Score(0))         // 分数 = 0
        .insert_resource(JumpState::default())  // 跳跃状态
        // ... 更多资源

    // ⑤ 注册各个阶段的系统
        .add_systems(Startup, (setup_camera, ...))          // 启动时运行一次
        .add_systems(OnEnter(GameState::MainMenu), ...)     // 进入主菜单时
        .add_systems(Update, (...).run_if(in_state(...)))   // 每帧运行（条件执行）
        .add_systems(OnExit(GameState::Playing), ...)       // 离开 Playing 时

    app.run();  // ⑥ 启动！
}
```

#### 状态 → 系统 对应表

| 状态 + 时机 | 运行的系统 |
|-------------|-----------|
| Startup（全局） | 设置相机、地面、加载音效 |
| 进入 MainMenu | 显示主菜单 UI、清理旧玩家和平台 |
| MainMenu 每帧 | 检测按钮点击 |
| 离开 MainMenu | 清理菜单 UI |
| 进入 Playing | 清理旧数据 → 生成第一个平台 → 生成玩家 → 显示分数 |
| Playing 每帧 | 蓄力 → 跳跃 → 平台生成 → 相机跟随 → 粒子特效（共 14 个系统） |
| 进入 GameOver | 显示游戏结束菜单 |
| GameOver 每帧 | 检测按钮点击 |
| 离开 GameOver | 清理菜单 UI |

> **🤔 思考题**: 为什么要"进入 Playing 时清理旧数据"？因为玩家可能点了"重新开始"——需要把上一局的玩家、平台、分数全部清掉再重新开始。

---

### 7.2 `player.rs` — 游戏的主角

这是最核心的模块，也是最长的文件。我们来拆解它的每个部分。

#### 7.2.1 数据定义

```rust
// 玩家初始位置：站在原点上方 1.5 单位处
pub const INITIAL_PLAYER_POS: Vec3 = Vec3::new(0.0, 1.5, 0.0);

// 蓄力器：记录鼠标按下的那一刻
pub struct Accumulator(pub Option<Instant>);
//  如果 None → 没有在蓄力
//  如果 Some(时间点) → 从那个时间点开始蓄力

// 跳跃状态：记录一次跳跃的所有信息
pub struct JumpState {
    pub start_pos: Vec3,         // 起跳位置
    pub end_pos: Vec3,           // 目标落点
    pub animation_duration: f32, // 动画持续时间
    pub falled: bool,            // 这次跳跃是否落空了
    pub completed: bool,         // 跳跃动画是否播放完了
}

// 掉落状态：记录掉落动画的信息
pub struct FallState {
    pub pos: Vec3,             // 掉落起始位置
    pub fall_type: FallType,   // 掉落类型：直落 或 倾斜
    pub completed: bool,       // 掉落是否结束
}
```

#### 7.2.2 核心系统：`player_jump` — 鼠标按下和松开的逻辑

这是整个游戏最核心的系统，让我们一步一步看：

```
🖱️ 鼠标按下（Left Button Pressed）
   │
   ├─ 条件：跳跃已完成 && 掉落已完成
   │
   ├─ 动作：记录当前时间 → Accumulator
   │         播放蓄力音效（循环播放）
   │
   ▼
   正在蓄力中...（角色被压扁、平台被压缩、粒子特效播放）

🖱️ 鼠标松开（Left Button Released）
   │
   ├─ 条件：跳跃已完成 && 掉落已完成 && 正在蓄力
   │
   ├─ 计算落点：
   │   距离 = 3.0 × 蓄力秒数
   │   方向 = 朝下一个平台的方向（X 轴或 Z 轴）
   │
   ├─ 开始跳跃动画
   │
   └─ 判断结果：
        ├─ 落点在新平台上 → 得分！+1，切换 CurrentPlatform
        ├─ 落点在当前平台上 → 原地站着，不得分
        ├─ 擦边当前平台 → 倾斜掉落
        ├─ 擦边下一个平台 → 倾斜掉落
        └─ 完全落空 → 直直掉落
```

对应代码的关键部分（简化版）：

```rust
// 鼠标按下 → 开始蓄力
if buttons.just_pressed(MouseButton::Left) {
    accumulator.0 = time.last_update();  // 记录开始时间
    // 播放蓄力音效...
}

// 鼠标松开 → 执行跳跃
if buttons.just_released(MouseButton::Left) && accumulator.0.is_some() {
    let elapsed = accumulator.0.unwrap().elapsed().as_secs_f32();  // 蓄力了多少秒
    // 落点 = 当前位置 + 3.0 × 蓄力秒数（朝平台方向）
    let landing_pos = player.translation + direction * 3.0 * elapsed;

    // 检查是否落在平台上
    if platform.is_landed_on_platform(landing_pos) {
        score += 1;  // 得分！
    } else {
        // 落空了...
    }
}
```

#### 7.2.3 蓄力动画：角色被压扁

```rust
// 蓄力时，角色 X 和 Z 方向膨胀，Y 方向压缩
player.scale.x = (player.scale.x + 0.12 * delta).min(1.3);  // 变宽（上限 1.3 倍）
player.scale.y = (player.scale.y - 0.15 * delta).max(0.6);  // 变矮（下限 0.6 倍）
player.scale.z = (player.scale.z + 0.12 * delta).min(1.3);  // 变厚

// 📐 修正：角色变矮时，同步下调 Y 位置，保持脚底不悬空
player.translation.y += scale_delta * 0.25;
```

> **🔧 改进点**: 这是本项目相比原始版本的改进之一——蓄力时角色底部始终贴合平台表面，不会出现悬空或陷入平台的视觉 bug。

#### 7.2.4 跳跃动画：画一道弧线

跳跃动画的核心是**绕中点旋转**：

```
         ● ← 最高点（弧线顶点）
        / \
       /   \
      /     \
     起点   终点（落点）
     ●       ●
     └───┬───┘
       中点（旋转轴心）
```

代码实现：

```rust
// 起止点的中点 = 旋转中心
let around_point = (start_pos + end_pos) / 2.0;

// 绕水平轴旋转（X 轴或 Z 轴，取决于跳跃方向）
let quat = Quat::from_axis_angle(axis, speed * delta);

// 计算旋转后的新位置
let offset = current_pos - around_point;  // 当前点相对于中心的位置
let rotated_offset = quat * offset;       // 旋转后的相对位置
let new_pos = around_point + rotated_offset;  // 旋转后的绝对位置

// 如果旋转到低于初始高度 → 跳跃结束，回到地面
if new_pos.y < INITIAL_PLAYER_POS.y {
    player.translation = end_pos;  // 直接放到终点
    jump_state.completed = true;
}
```

> **🧠 理解关键**: 跳跃不是真的"物理跳跃"，而是一个**动画**——角色沿着圆弧轨迹从起点旋转到终点。就像钟摆从左边摆到右边。

#### 7.2.5 掉落动画：两种方式

```rust
// 类型1：直直掉落 — 落空且没擦到任何平台
// Y 坐标匀速下降，直到 y < 0.5 → 游戏结束

// 类型2：倾斜掉落 — 落空但擦到了平台的边
// 先绕平台边缘旋转 90°（像被绊倒），然后直直掉落
```

#### 7.2.6 粒子特效：蓄力时的火花

蓄力时，角色周围会冒出彩色粒子。这是通过 `bevy_hanabi` 库实现的：

```rust
// 每 200ms 生成 3 个粒子
// 粒子颜色从白 → 黄 → 红渐变
// 粒子大小从 0.05 → 0 缩小
// 粒子从角色位置周围 1.0 半径的球体内随机生成
```

---

### 7.3 `platform.rs` — 脚下的方块

#### 7.3.1 平台形状

平台有两种形状：

```rust
pub enum PlatformShape {
    Box,       // 方块：1.5 × 1.0 × 1.5
    Cylinder,  // 圆柱：半径 0.75，高 1.0
}
```

#### 7.3.2 碰撞检测

碰撞检测是这个模块最重要的功能。它回答了"角色落在了平台上吗？"这个问题。

```
        ┌─────────────────┐
        │                 │
        │    平台 (Box)    │  ← 1.5 × 1.5 的正方形
        │                 │
        └─────────────────┘
             ↑
        落点在这个范围内？
```

```rust
// 检查落点是否在平台范围内
fn is_landed_on_platform(platform_pos, landing_pos) -> bool {
    // 方块：落点的 X 和 Z 与平台中心的差距都小于 0.75
    (landing_pos.x - platform_pos.x).abs() < 0.75
        && (landing_pos.z - platform_pos.z).abs() < 0.75
}

// 检查是否擦边（判断范围扩大了一个角色半径 0.2）
fn is_touched_player(platform_pos, landing_pos, player_radius) -> bool {
    // 方块：判断范围 = 0.75 + 0.2 = 0.95
    (landing_pos.x - platform_pos.x).abs() < 0.95
        && (landing_pos.z - platform_pos.z).abs() < 0.95
}
```

> **🎯 两种检测的区别**:
> - `is_landed_on_platform`：角色**站在**平台上 → 得分
> - `is_touched_player`：角色**擦到**平台边缘 → 不直接摔死，而是倾斜掉落

#### 7.3.3 平台生成逻辑

```rust
fn generate_next_platform() {
    // ① 当前平台在哪里？
    let current = current_platform.translation;

    // ② 随机距离：2.5 ~ 4.0
    let distance = rand::random::<f32>() * 1.5 + 2.5;

    // ③ 随机方向：沿 X 轴 或 沿 Z 轴
    let next_pos = if rand::random::<bool>() {
        Vec3::new(current.x + distance, 0.5, current.z)   // 右边
    } else {
        Vec3::new(current.x, 0.5, current.z - distance)   // 前方
    };

    // ④ 随机形状 + 随机颜色
    spawn_rand_platform(next_pos, NextPlatform);
}
```

#### 7.3.4 平台回弹动画

```rust
// 🔧 改进点：蓄力结束后平台平滑回弹，而不是瞬间恢复
// 蓄力中：平台 Y 轴被压缩
current_platform.scale.y -= 0.15 * delta;

// 蓄力结束：lerp（线性插值）平滑恢复到原始大小
current_platform.scale = current_platform.scale.lerp(Vec3::ONE, 5.0 * delta);
```

`lerp` 是 "linear interpolation"（线性插值）的缩写，它让数值平滑过渡，而不是突然跳变。

---

### 7.4 `camera.rs` — 眼睛和太阳

#### 7.4.1 场景布置

```rust
fn setup_camera() {
    // ① 方向光（模拟太阳光），带阴影
    commands.spawn((
        DirectionalLight {
            illuminance: 15000.0,        // 光照强度
            shadows_enabled: true,       // 🔧 改进点：启用阴影
        },
        Transform::from_xyz(2.0, 10.0, 8.0)  // 从右上方照下来
            .looking_at(Vec3::ZERO, Vec3::Y),
    ));

    // ② 3D 相机，从右下角看向原点
    commands.spawn((
        Camera3d::default(),
        Transform::from_translation(Vec3::new(-5.0, 8.0, 5.0))
            .looking_at(Vec3::ZERO, Vec3::Y),
    ));
}
```

#### 7.4.2 相机跟随

相机不会瞬间跳到玩家位置，而是**平滑跟随**：

```rust
fn move_camera() {
    // 目标位置 = 相机初始偏移 + 玩家当前位置
    let destination = INITIAL_CAMERA_POS + player.translation;

    // 如果玩家移动了（超过 0.1 单位），重新计算移动步长
    if player_moved {
        let delta = destination - camera.translation;
        camera_move_state.step = 0.05 * delta;  // 每帧移动剩余距离的 5%
    }

    // 平滑移动相机
    camera.translation = camera.translation + camera_move_state.step;
}
```

> **🎬 视觉效果**: 相机以每帧 5% 的速度追赶玩家位置。距离越远，步长越大；越近，步长越小。形成一个"缓动"效果，看起来非常自然。

---

### 7.5 `ui.rs` — 界面和音效

#### 7.5.1 UI 布局

主菜单的 UI 层级结构：

```
Node (全屏居中容器)
└── Node (纵向排列)
    ├── ImageNode (标题图 title.png)
    └── Button (开始按钮 btn_start.png)
```

Bevy 使用 **Flexbox 布局**来排布 UI，和网页 CSS 的 flexbox 非常相似：

```rust
Node {
    width: Val::Percent(100.),          // 宽度 100%
    height: Val::Percent(100.),         // 高度 100%
    align_items: AlignItems::Center,    // 子元素垂直居中
    justify_content: JustifyContent::Center, // 子元素水平居中
}
```

#### 7.5.2 按钮点击检测

```rust
fn click_button(
    interaction_query: Query<(&Interaction, &MenuButtonAction), Changed<Interaction>>,
    mut next_game_state: ResMut<NextState<GameState>>,
) {
    for (interaction, action) in &interaction_query {
        if *interaction == Interaction::Pressed {
            match action {
                MenuButtonAction::StartGame => next_game_state.set(GameState::Playing),
                MenuButtonAction::RestartGame => next_game_state.set(GameState::Playing),
                MenuButtonAction::BackToMainMenu => next_game_state.set(GameState::MainMenu),
            }
        }
    }
}
```

`Changed<Interaction>` 是一个**变更检测过滤器**——只有当按钮的交互状态发生变化时才触发，避免每帧重复处理。

#### 7.5.3 飘分效果（"+1"）

成功落地后，落点处会飘出一个蓝色的 "+1" 文字，然后慢慢上浮并淡出：

```rust
// ① 生成：在世界坐标处创建一个 "+1" UI 文本
// ② 同步：每帧把 3D 世界坐标投影到 2D 屏幕坐标
// ③ 上移：每帧 Y 坐标 +1.0
// ④ 淡出：每帧透明度 × 0.97（越来越透明）
// ⑤ 销毁：飘到一定高度后自动删除
```

> **🔑 关键技术**: `world_to_viewport` 函数将 3D 世界坐标转换为 2D 屏幕坐标，这是 3D 游戏中 UI 跟随 3D 物体的常见做法。

#### 7.5.4 音效系统

```rust
pub struct GameSounds {
    pub start: Handle<AudioSource>,         // 开始游戏音效
    pub accumulation: Handle<AudioSource>,  // 蓄力音效（循环播放）
    pub fall: Handle<AudioSource>,          // 掉落音效
    pub success: Handle<AudioSource>,       // 成功落地音效
}
```

- `Handle<AudioSource>` 是音频文件的"引用"，实际音频数据由 Bevy 的 `AssetServer` 管理
- `PlaybackSettings::DESPAWN`：播放完毕后自动删除实体
- `PlaybackSettings::LOOP`：循环播放（蓄力音效用）

---

## 8. 代码阅读路线图

面对 5 个源文件、500+ 行代码，从哪里开始读？按这个路线走，由浅入深：

### 路线总览

```
第1站    第2站      第3站      第4站       第5站
ui.rs → main.rs → camera.rs → platform.rs → player.rs
 🟢       🟡         🟡          🟠           🔴
简单     中等       中等       较难         最难
```

### 第1站：`ui.rs` — 从最简单的开始

**为什么先读这个？** UI 模块最容易理解——按钮、文字、菜单，概念直观，Bevy 代码也不复杂。

**阅读顺序：**
1. 先看 `GameState` 枚举（3 个状态）— 理解游戏有哪些状态
2. 再看 `setup_main_menu` — 看一个按钮是怎么创建的
3. 然后看 `click_button` — 看按钮点击是怎么处理的
4. 最后看 `setup_scoreboard` 和 `update_scoreboard` — 看分数是怎么显示的

**要搞懂的知识点：**
- `Commands::spawn()` — 创建 UI 元素
- `Node` 布局 — Flexbox（和 CSS 很像）
- `Interaction::Pressed` — 按钮交互

**挑战给自己**：找到创建"开始按钮"的那几行代码。

### 第2站：`main.rs` — 看懂总调度

**为什么第二个读？** main.rs 只有 100 行，但它告诉了你怎么把各个模块"拼起来"。

**阅读顺序：**
1. 先看 4 个 `mod` 声明 — 了解有哪些模块
2. 再看 `app.add_plugins(...)` — 了解用了哪些插件
3. 然后看 `.add_systems(OnEnter(GameState::MainMenu), ...)` — 看状态变化时做了什么
4. 跳过具体系统名，先理解 `Startup → OnEnter → Update → OnExit` 的结构

**要搞懂的知识点：**
- `App::new()` → `.add_plugins()` → `.add_systems()` → `.run()` 这个链式调用
- `OnEnter` / `Update` / `OnExit` 的区别
- `.run_if(in_state(...))` 条件运行

**挑战给自己**：找到 "Playing 状态下每帧运行的系统列表"。数一数有多少个系统？

### 第3站：`camera.rs` — 理解 3D 场景

**为什么第三个读？** 代码量小（不到 80 行），涉及 3D 基础概念（坐标、灯光、相机），但不涉及复杂逻辑。

**阅读顺序：**
1. 先看 `INITIAL_CAMERA_POS` — 相机初始位置在哪？
2. 再看 `setup_camera` — 灯光和相机是怎么放置的？
3. 然后看 `setup_ground` — 大地平面怎么来的？
4. 最后看 `move_camera` — 相机为什么能跟着玩家走？

**要搞懂的知识点：**
- `Vec3` 三维向量 — X（左右）、Y（上下）、Z（前后）
- `Transform` — 位置、旋转、缩放
- `DirectionalLight` — 方向光模拟太阳
- 平滑跟随的"lerp"思路

**挑战给自己**：如果把相机的初始位置 `(-5.0, 8.0, 5.0)` 改成 `(0.0, 20.0, 0.0)`，相机会从哪里看？试试！

### 第4站：`platform.rs` — 理解碰撞检测

**为什么第四个读？** 代码量适中（约 150 行），包含重要的碰撞检测逻辑，但不涉及动画。

**阅读顺序：**
1. 先看 `PlatformShape` 枚举 — Box 和 Cylinder
2. 再看 `is_landed_on_platform` — 怎么判断"站在平台上"？
3. 然后看 `is_touched_player` — "擦边"和"站上去"有什么区别？
4. 最后看 `generate_next_platform` — 新平台是怎么冒出来的？

**要搞懂的知识点：**
- 碰撞检测本质是"比大小"（AABB — 轴对齐包围盒）
- `rand::random()` 随机数
- `Component` 标记（`CurrentPlatform`, `NextPlatform`）

**挑战给自己**：如果想让平台只有 Cylinder（圆柱）没有 Box（方块），怎么改？

### 第5站：`player.rs` — 攻克核心逻辑

**为什么最后读？** 这是最长的文件（470+ 行），包含了最复杂的逻辑——蓄力、跳跃动画、掉落动画、粒子特效。

**阅读顺序：**
1. 先看数据结构：`Accumulator`, `JumpState`, `FallState` — 理解每个状态存了什么
2. 再看 `setup_player` — 玩家是怎么创建的
3. 然后看 `player_jump` — **核心中的核心**，鼠标按下/松开的完整逻辑
4. 接着看 `animate_jump` — 圆弧跳跃是怎么实现的
5. 最后看 `animate_fall` — 两种掉落方式

**要搞懂的知识点：**
- 四元数 `Quat` 用于旋转（不需要完全理解数学，知道它有这个作用就行）
- 圆弧运动 = 绕中点旋转
- `time.delta_secs()` 获取每帧的时间间隔
- `lerp` 平滑过渡

**挑战给自己**：找到 `3.0 * accumulator.0.as_ref().unwrap().elapsed().as_secs_f32()` 这行，把 `3.0` 改成 `5.0`，看看跳跃距离有什么变化。

---

## 9. 游戏流程全景图

下面是一次完整游戏的完整流程：

```
┌─────────────────────────────────────────────────────────────────┐
│                       启动游戏                                    │
│  setup_camera → setup_ground → setup_game_sounds                │
│  进入 MainMenu → setup_main_menu                                │
└─────────────────────────────────────────────────────────────────┘
                              │
                              ▼
              ┌───────────────────────────┐
              │    主菜单 (MainMenu)        │
              │  显示标题 + 开始按钮         │
              └───────────────────────────┘
                        │ 点击"开始"
                        ▼
┌─────────────────────────────────────────────────────────────────┐
│  进入 Playing:                                                   │
│  清理旧数据 → 生成第一个平台 → 生成玩家 → 显示分数面板             │
└─────────────────────────────────────────────────────────────────┘
                        │
                        ▼
              ┌─────────────────┐
              │   等待鼠标按下    │◀──────────────────────┐
              └────────┬────────┘                        │
                       │ 鼠标按下                          │
                       ▼                                  │
              ┌─────────────────┐                        │
              │   蓄力中...      │                        │
              │  · 角色压缩      │                        │
              │  · 平台压缩      │                        │
              │  · 粒子特效      │                        │
              │  · 蓄力音效      │                        │
              └────────┬────────┘                        │
                       │ 鼠标松开                          │
                       ▼                                  │
              ┌─────────────────┐                        │
              │   跳跃动画       │                        │
              │  圆弧轨迹旋转    │                        │
              └────────┬────────┘                        │
                       │                                  │
                ┌──────┴──────┐                          │
                ▼              ▼                          │
        ┌──────────┐   ┌──────────┐                      │
        │ 落在平台上│   │  落空了   │                      │
        └────┬─────┘   └────┬─────┘                      │
             │              │                             │
             ▼              ▼                             │
      ┌────────────┐  ┌────────────┐                     │
      │ +1 分       │  │ 掉落动画    │                    │
      │ 切换平台    │  │ 播放掉落音效│                    │
      │ 成功音效    │  └─────┬──────┘                    │
      │ 飘分效果    │        │                            │
      │ 生成新平台  │        ▼                            │
      │ 相机跟随    │ ┌────────────┐                     │
      └──────┬─────┘ │ GameOver   │                     │
             │       │ 游戏结束菜单│                     │
             └───────│ 重新开始？  │                     │
                     └────────────┘                     │
                           │                            │
                    点击"重新开始"───────────────────────┘
```

---

## 10. 动手实践：试试修改游戏

学习编程最好的方式就是动手改代码。下面是一些难度递进的练习，试试看！

### 🟢 初级：修改数值

**练习 1：改变角色跳跃距离**

在 `player.rs` 中找到这行：
```rust
- 3.0 * accumulator.0.as_ref().unwrap().elapsed().as_secs_f32()
+ 5.0 * accumulator.0.as_ref().unwrap().elapsed().as_secs_f32()
```
把 `3.0` 改成 `5.0` → 同样的蓄力时间跳得更远。试试改成 `1.5` 会怎样？

**练习 2：改变平台距离**

在 `platform.rs` 中找到：
```rust
let rand_distance = rand::random::<f32>() * 1.5 + 2.5;
```
- `1.5` 是距离的**变化范围**
- `2.5` 是**最小距离**
- 试改成 `* 2.0 + 3.0` → 平台更远更难

**练习 3：改变角色颜色**

在 `player.rs` 中找到：
```rust
MeshMaterial3d(materials.add(Color::Srgba(palettes::css::PINK)))
```
把 `PINK` 改成 `RED`、`GOLD`、`DEEP_SKY_BLUE` 等。完整颜色列表见 [Bevy CSS 颜色](https://docs.rs/bevy/latest/bevy/color/palettes/css/index.html)。

### 🟡 中级：添加功能

**练习 4：给平台加随机旋转**

在 `platform.rs` 的 `spawn_rand_platform` 函数中，修改 Transform：

```rust
Transform::from_translation(pos)
    .with_rotation(Quat::from_rotation_y(rand::random::<f32>() * std::f32::consts::TAU))
```

这会让每个平台随机旋转一个角度，游戏会更有挑战性。

**练习 5：添加最高分记录**

在 `ui.rs` 中添加一个新资源：
```rust
#[derive(Resource)]
pub struct HighScore(pub u32);
```

然后在 `player_jump` 中，每次得分时更新最高分。在 GameOver 菜单中显示 "最高分: XX"。

### 🔴 高级：修改机制

**练习 6：添加连击奖励**

连续成功落地时给额外加分。比如连续 3 次成功落地后，每次 +2 分。

**练习 7：相机角度随分数变化**

分数越高，相机越远或者角度越低，增加紧张感。

---

## 11. 常见问题排查

### Q: 编译时提示 "link.exe not found"？

这是 Windows 上缺少 C++ 编译工具链。解决方法：
1. 下载 [Visual Studio Build Tools](https://visualstudio.microsoft.com/downloads/#build-tools-for-visual-studio-2022)
2. 安装时勾选 "Desktop development with C++"
3. 重启终端

### Q: `cargo run` 后窗口一闪就消失了？

检查终端输出是否有错误信息。常见原因：
- 缺少资源文件（`assets/` 目录不完整）
- Bevy 版本不匹配

### Q: 如何加速编译？

```bash
# 方法1：使用快速编译配置（运行稍慢但编译快）
# 在 Cargo.toml 中添加：
[profile.dev]
opt-level = 1

# 方法2：启用 Bevy 的动态链接
# 在 Cargo.toml 中添加：
[features]
dynamic_linking = ["bevy/dynamic_linking"]
```

### Q: 游戏画面看起来不对？

- 检查 `assets/` 目录是否存在且文件完整
- 确认项目运行的当前目录是 `jump-jump-bevy/`

### Q: 我改了代码，但运行后没有变化？

1. 确保你保存了文件
2. 重新运行 `cargo run`（Bevy 没有热重载）
3. 如果编译报错，仔细看错误信息——Rust 的编译器错误信息非常详细

### Q: 为什么 Rust 编译这么慢？

Rust 的编译速度确实比 Python/JS 慢，因为它是编译型语言。但 Bevy 尤其慢，因为它依赖很多。解决方案：

- 使用 `cargo check` 代替 `cargo build`（只检查语法，不生成可执行文件，快 5-10 倍）
- 启用动态链接（见上面的配置）
- 升级电脑或耐心等待 😄

### Q: 我想在 Mac/Linux 上运行这个项目？

完全没问题！Rust 和 Bevy 都是跨平台的。只要安装了 Rust，直接 `cargo run` 即可。

### Q: 粒子特效不显示？

检查是否启用了 `bevy_hanabi` 插件（`main.rs` 中 `app.add_plugins(HanabiPlugin)`）。另外确保你的显卡驱动是最新的。

---

## 12. 进阶学习资源

### 12.1 官方文档
- [Bevy 官方教程](https://bevyengine.org/learn/book/) — 最好的 Bevy 入门资料
- [Bevy API 文档](https://docs.rs/bevy/latest/bevy/) — 查阅每个类型的详细说明
- [bevy_hanabi 文档](https://docs.rs/bevy_hanabi/latest/bevy_hanabi/) — 粒子特效库

### 12.2 关键概念速查

| 概念 | 一句话解释 | 本项目中的例子 |
|------|-----------|---------------|
| `App` | Bevy 应用容器 | `let mut app = App::new()` |
| `Commands` | 创建/修改/删除实体的命令队列 | `commands.spawn(...)` |
| `Query` | 从世界中筛选实体和组件 | `Query<&Transform, With<Player>>` |
| `Res` / `ResMut` | 读取/修改全局资源 | `Res<Score>`, `ResMut<JumpState>` |
| `Handle<T>` | 资源的引用（不持有实际数据） | `Handle<AudioSource>` |
| `Event` | 系统间通信的事件 | 可选的解耦方式 |
| `States` | 游戏状态机 | `GameState::Playing` |
| `Plugin` | 可复用的功能模块 | `DefaultPlugins`, `HanabiPlugin` |
| `Component` | 附加到实体上的数据 | `Player`, `CurrentPlatform` |
| `Resource` | 全局唯一的数据 | `Score`, `JumpState` |

### 12.3 项目中的 3 个改进

本项目相比原始实现做了 3 个改进，体现了良好的工程实践：

| # | 改进 | 效果 |
|---|------|------|
| 1 | **阴影** `shadows_enabled: true` | 方向光投射阴影，画面更真实 |
| 2 | **平台回弹** 使用 `lerp` | 蓄力结束后平台平滑恢复，不再是瞬间弹回 |
| 3 | **蓄力脚底贴合** Y 轴补偿 | 角色压缩时同步下调位置，脚底始终不悬空 |

### 12.4 深入理解 ECS：数据与逻辑的分离

如果你从其他编程范式（如面向对象）转过来，ECS 可能需要一点时间适应。这里用一个对比帮助你理解：

#### 面向对象（OOP）的做法

```rust
// ❌ 传统 OOP：数据和方法绑在一起
class Player {
    Vector3 position;
    float health;
    Mesh model;

    void jump() { /* 跳跃逻辑 */ }
    void take_damage() { /* 受伤逻辑 */ }
    void render() { /* 渲染逻辑 */ }
}
```

**问题**：当游戏变复杂，"玩家"类会越来越臃肿。而且"跳跃"和"受伤"和"渲染"这些完全不相关的逻辑都塞在一个类里。

#### ECS 的做法

```rust
// ✅ ECS：数据是数据，逻辑是逻辑，完全分开

// 组件（纯数据）
struct Position(Vec3);
struct Health(f32);
struct Player;         // 空标记组件
struct Enemy;          // 空标记组件

// 系统（纯逻辑）
fn jump_system(q: Query<&mut Position, With<Player>>) {
    // 只处理"有 Position 且是 Player"的实体
}

fn damage_system(q: Query<&mut Health>) {
    // 处理所有"有 Health"的实体（玩家和敌人都能受伤）
}

fn render_system(q: Query<(&Position, &Mesh)>) {
    // 渲染所有"有 Position 和 Mesh"的实体
}
```

**优势**：
- 🔄 灵活组合：想给"敌人"加上"跳跃"能力？给它加个 `Jump` 组件就行，不需要改其他代码
- ⚡ 性能好：系统同时处理所有符合条件的实体（缓存友好）
- 🧩 易维护：新增功能 = 新增组件 + 新增系统，不影响已有代码

### 12.5 3D 坐标系统快速入门

在 3D 游戏里，每个物体的位置用 `(X, Y, Z)` 表示：

```
              Y (上)
              │
              │
              │
              │
             / \ 
            /   \ 
           /     \ 
          ───────────── X (右)
         / 原点(0,0,0)
        /
       /
      Z (前)
     (朝屏幕里面)
```

在 Bevy 中使用 `Vec3`：

```rust
Vec3::new(x, y, z)  // 创建三维坐标
Vec3::ZERO           // (0, 0, 0) — 原点
Vec3::X              // (1, 0, 0) — X 轴方向
Vec3::Y              // (0, 1, 0) — Y 轴方向（上）
Vec3::Z              // (0, 0, 1) — Z 轴方向
Vec3::NEG_X          // (-1, 0, 0) — X 轴反方向
```

本项目中的坐标系：
- **玩家初始位置**: `(0.0, 1.5, 0.0)` — 原点上方 1.5 单位
- **平台位置**: `(x, 0.5, z)` — Y=0.5（平台高度）
- **相机位置**: `(-5.0, 8.0, 5.0) + 玩家位置` — 玩家右后方、高处
- **灯光位置**: `(2.0, 10.0, 8.0)` — 固定的斜上方

### 12.6 Cargo.toml 配置详解

```toml
[package]
name = "jump-jump"        # 项目名称
version = "0.1.0"          # 版本号（语义化版本）
edition = "2024"           # Rust 语言版本（2024 是最新的）

[dependencies]
bevy = { version = "0.18.1", features = ["mp3"] }
# ↑ Bevy 游戏引擎 0.18.1 版本
# features = ["mp3"]：启用 MP3 音频支持（默认只支持 WAV/OGG）

bevy_hanabi = "0.18.0"
# ↑ Hanabi 粒子特效库

rand = "0.10.1"
# ↑ 随机数库（生成随机平台颜色、形状、位置）
```

> **💡 `features` 是什么？** Cargo 的 feature 机制让库可以选择性地包含功能。Bevy 默认不带 MP3 解码器（减小体积），需要显式开启。就像买手机时选择要不要无线充电——不是所有人都需要。

### 12.7 推荐学习路径

学完本项目后，如果你还想继续深入游戏开发：

```
本指南 (Jump-Jump Bevy)
    │
    ├─ 想深入 Bevy →
    │   1. Bevy 官方教程的"贪吃蛇"示例
    │   2. Bevy 官方示例库 (bevy/examples)
    │   3. Unofficial Bevy Cheat Book (bevy-cheatbook.github.io)
    │
    ├─ 想学 Rust →
    │   1. 《The Rust Programming Language》(the book, 免费在线阅读)
    │   2. Rustlings (交互式练习)
    │   3. Rust by Example (实例学习)
    │
    └─ 想做更大的项目 →
        1. 给 Jump-Jump 添加新功能（参考第 10 节的练习）
        2. 用 Bevy 做一个自己的小游戏（俄罗斯方块、打砖块等）
        3. 参与 Bevy 社区的开源项目
```

本项目相比原始实现做了 3 个改进，体现了良好的工程实践：

| # | 改进 | 效果 |
|---|------|------|
| 1 | **阴影** `shadows_enabled: true` | 方向光投射阴影，画面更真实 |
| 2 | **平台回弹** 使用 `lerp` | 蓄力结束后平台平滑恢复，不再是瞬间弹回 |
| 3 | **蓄力脚底贴合** Y 轴补偿 | 角色压缩时同步下调位置，脚底始终不悬空 |

---

## 🎉 总结

恭喜你读完了这份学习指南！你现在了解了：

- ✅ Bevy ECS 架构的基本概念
- ✅ 一个完整 3D 游戏的项目结构
- ✅ 状态机驱动的游戏流程
- ✅ 蓄力 → 跳跃 → 碰撞检测 → 得分 的完整游戏循环
- ✅ 3D 相机、光照、粒子特效、UI、音效的基本用法

接下来，尝试运行游戏，修改一些参数，添加一个小功能——动手是最好的学习方式！

---

> 📝 **文档版本**: 2.0 | **最后更新**: 2026-05-31 | **适用项目版本**: jump-jump v0.1.0
>
> 本文档覆盖：Rust 基础语法 | Bevy ECS 核心概念 | 项目逐模块详解 | 代码阅读路线图 | 动手练习 | 常见问题
> 总字数约 12,000 字，预计阅读时间 45-60 分钟。
