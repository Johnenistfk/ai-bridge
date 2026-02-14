# AI Bridge Server 🌉

Servidor ponte leve em Rust que roda em uma máquina fraca (i3 1ª geração, 4GB RAM) e faz a intermediação entre a máquina principal (ArchLinux/Hyprland) e as APIs de AI (OpenAI GPT e Anthropic Claude).

## Arquitetura

```
┌─────────────────────┐         ┌──────────────────────┐         ┌─────────────────┐
│   Máquina Principal │         │   Bridge Server      │         │   AI APIs       │
│   ArchLinux/Hyprland│◄──────► │   (i3/4GB - Rust)    │◄──────► │   OpenAI / Claude│
│                     │  HTTP   │   Port 8390          │  HTTPS  │                 │
│   - Comandos de voz │  LAN    │   - Roteamento       │         │                 │
│   - Exec. de tarefas│         │   - Auth via API Key  │         │                 │
│   - Interface UI    │         │   - Cache (futuro)   │         │                 │
└─────────────────────┘         └──────────────────────┘         └─────────────────┘
```

## Requisitos

- Rust 1.75+ (instalação: `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`)
- Conexão com a internet (para APIs)
- API key do OpenAI e/ou Claude

## Setup Rápido

```bash
# 1. Clone o repositório
git clone https://github.com/seu-usuario/ai-bridge.git
cd ai-bridge

# 2. Copie a configuração de exemplo
cp config.example.toml config.toml

# 3. Edite com suas API keys
nano config.toml

# 4. Compile em modo release (otimizado para máquina fraca)
cargo build --release

# 5. Execute
./target/release/ai-bridge
```

## Configuração

Edite `config.toml` (NÃO é commitado no git):

| Campo | Descrição |
|-------|-----------|
| `server.host` | `0.0.0.0` para aceitar conexões da LAN |
| `server.port` | Porta do servidor (padrão: 8390) |
| `openai.api_key` | Sua chave da OpenAI |
| `claude.api_key` | Sua chave da Anthropic |
| `security.bridge_api_key` | Chave compartilhada entre suas máquinas |
| `security.admin_password` | Senha sudo da máquina principal (opcional) |

### Gerar uma chave segura para bridge_api_key:
```bash
openssl rand -hex 32
```

## Endpoints da API

### Health Check
```bash
curl http://BRIDGE_IP:8390/api/health
```

### Chat (provider automático)
```bash
curl -X POST http://BRIDGE_IP:8390/api/chat \
  -H "Authorization: Bearer SUA_BRIDGE_API_KEY" \
  -H "Content-Type: application/json" \
  -d '{
    "messages": [
      {"role": "user", "content": "Olá, como você está?"}
    ]
  }'
```

### Chat com provider específico
```bash
# Forçar OpenAI
curl -X POST http://BRIDGE_IP:8390/api/chat/openai \
  -H "Authorization: Bearer SUA_BRIDGE_API_KEY" \
  -H "Content-Type: application/json" \
  -d '{
    "messages": [
      {"role": "system", "content": "Você é um assistente para ArchLinux com Hyprland"},
      {"role": "user", "content": "Como abrir o Firefox via terminal?"}
    ]
  }'

# Forçar Claude
curl -X POST http://BRIDGE_IP:8390/api/chat/claude \
  -H "X-API-Key: SUA_BRIDGE_API_KEY" \
  -H "Content-Type: application/json" \
  -d '{
    "messages": [
      {"role": "user", "content": "Liste os pacotes instalados no Arch"}
    ],
    "max_tokens": 1024
  }'
```

### Com System Prompt
```bash
curl -X POST http://BRIDGE_IP:8390/api/chat \
  -H "Authorization: Bearer SUA_BRIDGE_API_KEY" \
  -H "Content-Type: application/json" \
  -d '{
    "messages": [
      {"role": "user", "content": "Abra o terminal kitty"}
    ],
    "system_prompt": "Você é um assistente de sistema ArchLinux/Hyprland. Responda com comandos executáveis."
  }'
```

## Deploy na Máquina Fraca (i3/4GB)

### Compilar na máquina principal e copiar:
```bash
# Na máquina principal (mais rápida para compilar)
cargo build --release

# Copiar o binário para a máquina fraca
scp target/release/ai-bridge user@MAQUINA_FRACA_IP:~/ai-bridge/
scp config.toml user@MAQUINA_FRACA_IP:~/ai-bridge/
```

### Criar serviço systemd na máquina fraca:
```bash
sudo tee /etc/systemd/system/ai-bridge.service << 'EOF'
[Unit]
Description=AI Bridge Server
After=network-online.target
Wants=network-online.target

[Service]
Type=simple
User=john
WorkingDirectory=/home/john/ai-bridge
ExecStart=/home/john/ai-bridge/ai-bridge
Restart=always
RestartSec=5
Environment=RUST_LOG=info

[Install]
WantedBy=multi-user.target
EOF

sudo systemctl enable ai-bridge
sudo systemctl start ai-bridge
sudo systemctl status ai-bridge
```

## Otimizações para Máquina Fraca

O binário é compilado com:
- `opt-level = "s"` → Otimizado para tamanho menor
- `lto = true` → Link Time Optimization
- `strip = true` → Sem símbolos de debug
- `panic = "abort"` → Binário menor

Uso estimado de memória: **~5-10MB RAM** em idle.

## Roadmap

- [x] **Fase 1**: Bridge Server (API proxy para GPT/Claude)
- [ ] **Fase 2**: Cliente na máquina principal (captura de voz)
- [ ] **Fase 3**: Executor de comandos do sistema (Hyprland/sudo)
- [ ] **Fase 4**: Interface de configuração (TUI/Web)
- [ ] **Fase 5**: Cache de respostas inteligente
- [ ] **Fase 6**: Histórico de conversas persistente

## Segurança

- `config.toml` está no `.gitignore` — suas chaves **nunca** vão para o GitHub
- Autenticação via `bridge_api_key` em todas as rotas (exceto health check)
- Suporte a `allowed_ips` para restringir acesso à LAN
- Senha admin armazenada apenas localmente

## Licença

MIT
