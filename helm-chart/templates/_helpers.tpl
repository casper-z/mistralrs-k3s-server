{{/*
=============================================================================
通用模板助手函数
=============================================================================
*/}}

{{- define "app.name" -}}
{{- default .Chart.Name .Values.nameOverride | trunc 63 | trimSuffix "-" }}
{{- end }}

{{- define "app.fullname" -}}
{{- if .Values.fullnameOverride }}
{{- .Values.fullnameOverride | trunc 63 | trimSuffix "-" }}
{{- else }}
{{- $name := default .Chart.Name .Values.nameOverride }}
{{- if contains $name .Release.Name }}
{{- .Release.Name | trunc 63 | trimSuffix "-" }}
{{- else }}
{{- printf "%s-%s" .Release.Name $name | trunc 63 | trimSuffix "-" }}
{{- end }}
{{- end }}
{{- end }}

{{- define "app.chart" -}}
{{- printf "%s-%s" .Chart.Name .Chart.Version | replace "+" "_" | trunc 63 | trimSuffix "-" }}
{{- end }}

{{/*
通用 labels
*/}}
{{- define "app.labels" -}}
helm.sh/chart: {{ include "app.chart" . }}
app.kubernetes.io/managed-by: {{ .Release.Service }}
app.kubernetes.io/part-of: {{ include "app.name" . }}
environment: {{ .Values.global.environment }}
{{- end }}

{{/*
服务账户名称
*/}}
{{- define "app.serviceAccountName" -}}
{{- if .Values.serviceAccount.create }}
{{- default (include "app.fullname" .) .Values.serviceAccount.name }}
{{- else }}
{{- default "default" .Values.serviceAccount.name }}
{{- end }}
{{- end }}

{{/*
=============================================================================
服务专用助手函数
=============================================================================
*/}}

{{/*
生成服务的完整名称
用法: {{ include "app.serviceName" (dict "root" . "service" "bg01") }}
*/}}
{{- define "app.serviceName" -}}
{{- printf "%s-%s" .root.Release.Name .service | trunc 63 | trimSuffix "-" }}
{{- end }}

{{/*
服务 labels
用法: {{ include "app.serviceLabels" (dict "root" . "service" "bg01") }}
*/}}
{{- define "app.serviceLabels" -}}
{{ include "app.labels" .root }}
app.kubernetes.io/name: {{ .service }}
app.kubernetes.io/instance: {{ .root.Release.Name }}
app.kubernetes.io/component: {{ .service }}
{{- end }}

{{/*
服务 selector labels
*/}}
{{- define "app.serviceSelectorLabels" -}}
app.kubernetes.io/name: {{ .service }}
app.kubernetes.io/instance: {{ .root.Release.Name }}
app.kubernetes.io/component: {{ .service }}
{{- end }}

{{/*
=============================================================================
连接字符串助手
=============================================================================
*/}}

{{/*
MongoDB 连接地址
*/}}
{{- define "app.mongoHost" -}}
{{- if .Values.mongodb.enabled }}
{{- printf "%s-mongodb" .Release.Name }}
{{- else }}
{{- .Values.externalMongodb.host }}
{{- end }}
{{- end }}

{{- define "app.mongoUri" -}}
{{- if .Values.mongodb.enabled }}
{{- $host := printf "%s-mongodb" .Release.Name }}
{{- $user := index .Values.mongodb.auth.usernames 0 }}
{{- $db := index .Values.mongodb.auth.databases 0 }}
{{- printf "mongodb://%s:$(MONGO_PASSWORD)@%s:27017/%s?authSource=%s" $user $host $db $db }}
{{- end }}
{{- end }}

{{/*
Redis 连接地址
*/}}
{{- define "app.redisHost" -}}
{{- if .Values.redis.enabled }}
{{- printf "%s-redis-master" .Release.Name }}
{{- else }}
{{- .Values.externalRedis.host }}
{{- end }}
{{- end }}

{{/*
MQTT 连接地址
*/}}
{{- define "app.mqttHost" -}}
{{- if .Values.emqx.enabled }}
{{- printf "%s-emqx" .Release.Name }}
{{- else if .Values.mosquitto.enabled }}
{{- printf "%s-mosquitto" .Release.Name }}
{{- else }}
{{- .Values.externalMqtt.host }}
{{- end }}
{{- end }}
