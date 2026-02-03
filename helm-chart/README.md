# 微服务应用 Helm Chart

MongoDB + Redis + MQTT + 多业务服务（bg01, bg02, bg03）的 Kubernetes 部署方案。

## 📁 项目结构

```
my-project/
├── README.md
├── src/
│   ├── bg01/
│   ├── bg02/
│   └── bg03/
├── dockerfile/
│   ├── bg01.Dockerfile
│   ├── bg02.Dockerfile
│   └── bg03.Dockerfile
├── helm-chart/
│   ├── Chart.yaml
│   ├── values.yaml
│   ├── values-dev.yaml
│   ├── values-staging.yaml
│   ├── values-prod.yaml
│   └── templates/
│       ├── _helpers.tpl
│       ├── deployments.yaml
│       └── ...
└── Makefile
```

## 🚀 快速开始

### 1. 安装依赖

```bash
# 添加仓库
helm repo add bitnami https://charts.bitnami.com/bitnami
helm repo add emqx https://repos.emqx.io/charts
helm repo update

# 下载依赖
helm dependency update
```

### 2. 修改镜像配置

编辑 `values.yaml`，替换为你的镜像：

```yaml
bg01:
  image:
    repository: your-registry/bg01
    tag: "1.0.0"

bg02:
  image:
    repository: your-registry/bg02
    tag: "1.0.0"

bg03:
  image:
    repository: your-registry/bg03
    tag: "1.0.0"
```

### 3. 部署

```bash
# 开发环境
helm install myapp . -f values.yaml -f values-dev.yaml -n dev --create-namespace

# 生产环境
helm install myapp . -f values.yaml -f values-prod.yaml -n prod --create-namespace \
  --set mongodb.auth.rootPassword=$MONGO_ROOT_PWD \
  --set mongodb.auth.passwords[0]=$MONGO_APP_PWD \
  --set redis.auth.password=$REDIS_PWD \
  --set secrets.data.JWT_SECRET=$JWT_SECRET
```

### 4. 验证

```bash
# 查看状态
helm status myapp -n dev

# 查看 Pods
kubectl get pods -n dev

# 查看日志
kubectl logs -l app.kubernetes.io/component=bg01 -n dev -f
```

## 🔗 服务连接信息

部署后，业务服务可以通过以下环境变量获取连接信息：

| 环境变量 | 说明 | 示例值 |
|---------|------|--------|
| `MONGO_HOST` | MongoDB 地址 | `myapp-mongodb` |
| `MONGO_PORT` | MongoDB 端口 | `27017` |
| `MONGO_URI` | 完整连接串 | `mongodb://app:xxx@myapp-mongodb:27017/appdb` |
| `REDIS_HOST` | Redis 地址 | `myapp-redis-master` |
| `REDIS_PORT` | Redis 端口 | `6379` |
| `REDIS_PASSWORD` | Redis 密码 | (from secret) |
| `MQTT_HOST` | MQTT Broker | `myapp-emqx` 或 `myapp-mosquitto` |
| `MQTT_PORT` | MQTT 端口 | `1883` |

## 📝 添加新服务

如果需要添加 bg04，只需：

1. 在 `values.yaml` 添加配置：

```yaml
bg04:
  enabled: true
  name: bg04
  <<: *serviceDefaults
  image:
    repository: your-registry/bg04
    tag: "latest"
```

2. 在 `templates/deployments.yaml` 和 `templates/services.yaml` 的服务列表中添加：

```yaml
{{- $services := list "bg01" "bg02" "bg03" "bg04" -}}
```

3. 更新 Ingress 路由（如需要）。

## 🔄 升级与回滚

```bash
# 升级（更新镜像版本）
helm upgrade myapp . -f values.yaml -f values-prod.yaml \
  --set bg01.image.tag=v1.2.0

# 查看历史
helm history myapp

# 回滚
helm rollback myapp 1
```

## 🛠️ 调试

```bash
# 渲染模板预览
helm template myapp . -f values.yaml -f values-dev.yaml

# Dry-run
helm install myapp . --dry-run --debug
```

## ⚙️ MQTT 选择

| 方案 | 适用场景 | 配置 |
|------|---------|------|
| EMQX | 生产环境，需要集群、Dashboard | `emqx.enabled: true` |
| Mosquitto | 开发测试，轻量级 | `mosquitto.enabled: true` |

## 📚 参考

- [Bitnami MongoDB Chart](https://github.com/bitnami/charts/tree/main/bitnami/mongodb)
- [Bitnami Redis Chart](https://github.com/bitnami/charts/tree/main/bitnami/redis)
- [EMQX Helm Chart](https://github.com/emqx/emqx/tree/master/deploy/charts/emqx)
