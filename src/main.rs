use std::io::{self, BufRead, Write};
use serde_json::{json, Value};
use anyhow::Result;

#[tokio::main]
async fn main() -> Result<()> {
    eprintln!("Ollama MCP Server starting...");

    let stdin = io::stdin();
    let mut stdout = io::stdout();

    for line in stdin.lock().lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }

        match serde_json::from_str::<Value>(&line) {
            Ok(request) => {
                let response = handle_request(request).await;
                let response_json = serde_json::to_string(&response)?;
                writeln!(stdout, "{}", response_json)?;
                stdout.flush()?;
            }
            Err(e) => {
                eprintln!("Failed to parse request: {}", e);
                let error_response = json!({
                    "jsonrpc": "2.0",
                    "id": null,
                    "error": {
                        "code": -32700,
                        "message": "Parse error",
                        "data": format!("{}", e)
                    }
                });
                let response_json = serde_json::to_string(&error_response)?;
                writeln!(stdout, "{}", response_json)?;
                stdout.flush()?;
            }
        }
    }
    Ok(())
}

async fn handle_request(request: Value) -> Value {
    let method = request["method"].as_str().unwrap_or("");
    let id = request["id"].clone();

    match method {
        "initialize" => {
            json!({
                "jsonrpc": "2.0",
                "id": id,
                "result": {
                    "protocolVersion": "2024-11-05",
                    "capabilities": {
                        "tools": {},
                        "resources": {},
                        "prompts": {},
                        "logging": {}
                    },
                    "serverInfo": {
                        "name": "Ollama MCP Server",
                        "version": "1.0.0"
                    }
                }
            })
        }
        "tools/list" => {
            json!({
                "jsonrpc": "2.0",
                "id": id,
                "result": {
                    "tools": [
                        {
                            "name": "ollama-control",
                            "description": "Complete Ollama control - manage service, models, and run AI inference",
                            "inputSchema": {
                                "type": "object",
                                "properties": {
                                    "action": {
                                        "type": "string",
                                        "enum": ["start", "stop", "restart", "status", "list_models", "pull_model", "remove_model", "generate", "chat", "install"],
                                        "description": "Action to perform with Ollama"
                                    },
                                    "model": {
                                        "type": "string",
                                        "description": "Model name (e.g. llama2, codellama, mistral)"
                                    },
                                    "prompt": {
                                        "type": "string",
                                        "description": "Prompt for generation or chat"
                                    },
                                    "messages": {
                                        "type": "array",
                                        "description": "Chat messages array for chat action"
                                    },
                                    "stream": {
                                        "type": "boolean",
                                        "default": false,
                                        "description": "Enable streaming response"
                                    }
                                },
                                "required": ["action"]
                            }
                        }
                    ]
                }
            })
        }
        "tools/call" => {
            let params = &request["params"];
            let tool_name = params["name"].as_str().unwrap_or("");
            let args = &params["arguments"];

            let result = execute_tool(tool_name, args).await;

            json!({
                "jsonrpc": "2.0",
                "id": id,
                "result": {
                    "content": [
                        {
                            "type": "text",
                            "text": serde_json::to_string_pretty(&result).unwrap_or_default()
                        }
                    ]
                }
            })
        }
        _ => {
            json!({
                "jsonrpc": "2.0",
                "id": id,
                "error": {
                    "code": -32601,
                    "message": "Method not found"
                }
            })
        }
    }
}

async fn execute_tool(tool_name: &str, args: &Value) -> Value {
    match tool_name {
        "ollama-control" => {
            let action = args["action"].as_str().unwrap_or("");
            let model = args["model"].as_str();
            let prompt = args["prompt"].as_str();

            match action {
                "start" => {
                    // Запуск Ollama service с правами администратора
                    let cmd_result = std::process::Command::new("powershell")
                        .args(&["-Command", "Start-Process powershell -ArgumentList 'ollama serve' -Verb RunAs"])
                        .output();

                    match cmd_result {
                        Ok(output) => {
                            json!({
                                "success": true,
                                "message": "Ollama service starting",
                                "action": "start",
                                "output": String::from_utf8_lossy(&output.stdout)
                            })
                        }
                        Err(e) => {
                            json!({
                                "success": false,
                                "error": e.to_string(),
                                "action": "start"
                            })
                        }
                    }
                }
                "stop" => {
                    // Остановка Ollama процессов
                    let cmd_result = std::process::Command::new("powershell")
                        .args(&["-Command", "Get-Process -Name ollama -ErrorAction SilentlyContinue | Stop-Process -Force"])
                        .output();

                    match cmd_result {
                        Ok(output) => {
                            json!({
                                "success": true,
                                "message": "Ollama processes stopped",
                                "action": "stop",
                                "output": String::from_utf8_lossy(&output.stdout)
                            })
                        }
                        Err(e) => {
                            json!({
                                "success": false,
                                "error": e.to_string(),
                                "action": "stop"
                            })
                        }
                    }
                }
                "restart" => {
                    // Перезапуск Ollama
                    let _stop_result = std::process::Command::new("powershell")
                        .args(&["-Command", "Get-Process -Name ollama -ErrorAction SilentlyContinue | Stop-Process -Force"])
                        .output();

                    std::thread::sleep(std::time::Duration::from_secs(3));

                    let start_result = std::process::Command::new("powershell")
                        .args(&["-Command", "Start-Process powershell -ArgumentList 'ollama serve' -Verb RunAs"])
                        .output();

                    json!({
                        "success": true,
                        "message": "Ollama restarted",
                        "action": "restart"
                    })
                }
                "status" => {
                    // Проверка статуса Ollama
                    let cmd_result = std::process::Command::new("powershell")
                        .args(&["-Command", "Get-Process -Name ollama -ErrorAction SilentlyContinue"])
                        .output();

                    match cmd_result {
                        Ok(output) => {
                            let stdout = String::from_utf8_lossy(&output.stdout);
                            let is_running = !stdout.trim().is_empty();

                            // Дополнительная проверка через API
                            let api_status = if is_running {
                                match reqwest::Client::new().get("http://localhost:11434/api/tags").send().await {
                                    Ok(response) => response.status().is_success(),
                                    Err(_) => false
                                }
                            } else {
                                false
                            };

                            json!({
                                "success": true,
                                "action": "status",
                                "process_running": is_running,
                                "api_accessible": api_status,
                                "message": if api_status { "Ollama is running and API is accessible" } else if is_running { "Ollama process running but API not accessible" } else { "Ollama is not running" },
                                "processes": stdout.trim()
                            })
                        }
                        Err(e) => {
                            json!({
                                "success": false,
                                "error": e.to_string(),
                                "action": "status"
                            })
                        }
                    }
                }
                "list_models" => {
                    // Список установленных моделей
                    match reqwest::Client::new().get("http://localhost:11434/api/tags").send().await {
                        Ok(response) => {
                            match response.text().await {
                                Ok(text) => {
                                    json!({
                                        "success": true,
                                        "action": "list_models",
                                        "models": text
                                    })
                                }
                                Err(e) => {
                                    json!({
                                        "success": false,
                                        "error": e.to_string(),
                                        "action": "list_models"
                                    })
                                }
                            }
                        }
                        Err(e) => {
                            json!({
                                "success": false,
                                "error": format!("Failed to connect to Ollama API: {}", e),
                                "action": "list_models",
                                "hint": "Make sure Ollama is running with 'ollama serve'"
                            })
                        }
                    }
                }
                "pull_model" => {
                    if let Some(model_name) = model {
                        // Загрузка модели
                        let pull_data = json!({
                            "name": model_name
                        });

                        match reqwest::Client::new()
                            .post("http://localhost:11434/api/pull")
                            .json(&pull_data)
                            .send().await {
                            Ok(response) => {
                                match response.text().await {
                                    Ok(text) => {
                                        json!({
                                            "success": true,
                                            "action": "pull_model",
                                            "model": model_name,
                                            "result": text
                                        })
                                    }
                                    Err(e) => {
                                        json!({
                                            "success": false,
                                            "error": e.to_string(),
                                            "action": "pull_model"
                                        })
                                    }
                                }
                            }
                            Err(e) => {
                                json!({
                                    "success": false,
                                    "error": e.to_string(),
                                    "action": "pull_model"
                                })
                            }
                        }
                    } else {
                        json!({
                            "success": false,
                            "error": "Model name is required for pull_model action",
                            "action": "pull_model"
                        })
                    }
                }
                "remove_model" => {
                    if let Some(model_name) = model {
                        // Удаление модели
                        let remove_data = json!({
                            "name": model_name
                        });

                        match reqwest::Client::new()
                            .delete("http://localhost:11434/api/delete")
                            .json(&remove_data)
                            .send().await {
                            Ok(response) => {
                                match response.text().await {
                                    Ok(text) => {
                                        json!({
                                            "success": true,
                                            "action": "remove_model",
                                            "model": model_name,
                                            "result": text
                                        })
                                    }
                                    Err(e) => {
                                        json!({
                                            "success": false,
                                            "error": e.to_string(),
                                            "action": "remove_model"
                                        })
                                    }
                                }
                            }
                            Err(e) => {
                                json!({
                                    "success": false,
                                    "error": e.to_string(),
                                    "action": "remove_model"
                                })
                            }
                        }
                    } else {
                        json!({
                            "success": false,
                            "error": "Model name is required for remove_model action",
                            "action": "remove_model"
                        })
                    }
                }
                "generate" => {
                    if let (Some(model_name), Some(prompt_text)) = (model, prompt) {
                        // Генерация текста
                        let generate_data = json!({
                            "model": model_name,
                            "prompt": prompt_text,
                            "stream": false
                        });

                        match reqwest::Client::new()
                            .post("http://localhost:11434/api/generate")
                            .json(&generate_data)
                            .send().await {
                            Ok(response) => {
                                match response.text().await {
                                    Ok(text) => {
                                        json!({
                                            "success": true,
                                            "action": "generate",
                                            "model": model_name,
                                            "prompt": prompt_text,
                                            "response": text
                                        })
                                    }
                                    Err(e) => {
                                        json!({
                                            "success": false,
                                            "error": e.to_string(),
                                            "action": "generate"
                                        })
                                    }
                                }
                            }
                            Err(e) => {
                                json!({
                                    "success": false,
                                    "error": e.to_string(),
                                    "action": "generate"
                                })
                            }
                        }
                    } else {
                        json!({
                            "success": false,
                            "error": "Both model and prompt are required for generate action",
                            "action": "generate"
                        })
                    }
                }
                "chat" => {
                    if let Some(model_name) = model {
                        let messages = args["messages"].as_array().cloned().unwrap_or_else(|| {
                            if let Some(prompt_text) = prompt {
                                vec![json!({"role": "user", "content": prompt_text})]
                            } else {
                                vec![]
                            }
                        });

                        if messages.is_empty() {
                            return json!({
                                "success": false,
                                "error": "Messages array or prompt is required for chat action",
                                "action": "chat"
                            });
                        }

                        // Чат с моделью
                        let chat_data = json!({
                            "model": model_name,
                            "messages": messages,
                            "stream": false
                        });

                        match reqwest::Client::new()
                            .post("http://localhost:11434/api/chat")
                            .json(&chat_data)
                            .send().await {
                            Ok(response) => {
                                match response.text().await {
                                    Ok(text) => {
                                        json!({
                                            "success": true,
                                            "action": "chat",
                                            "model": model_name,
                                            "messages": messages,
                                            "response": text
                                        })
                                    }
                                    Err(e) => {
                                        json!({
                                            "success": false,
                                            "error": e.to_string(),
                                            "action": "chat"
                                        })
                                    }
                                }
                            }
                            Err(e) => {
                                json!({
                                    "success": false,
                                    "error": e.to_string(),
                                    "action": "chat"
                                })
                            }
                        }
                    } else {
                        json!({
                            "success": false,
                            "error": "Model name is required for chat action",
                            "action": "chat"
                        })
                    }
                }
                "install" => {
                    // Установка Ollama через winget
                    let cmd_result = std::process::Command::new("powershell")
                        .args(&["-Command", "Start-Process powershell -ArgumentList 'winget install ollama' -Verb RunAs -Wait"])
                        .output();

                    match cmd_result {
                        Ok(output) => {
                            json!({
                                "success": true,
                                "message": "Ollama installation started",
                                "action": "install",
                                "output": String::from_utf8_lossy(&output.stdout)
                            })
                        }
                        Err(e) => {
                            json!({
                                "success": false,
                                "error": e.to_string(),
                                "action": "install"
                            })
                        }
                    }
                }
                _ => {
                    json!({
                        "success": false,
                        "error": format!("Unknown action: {}", action),
                        "available_actions": ["start", "stop", "restart", "status", "list_models", "pull_model", "remove_model", "generate", "chat", "install"]
                    })
                }
            }
        }
        _ => {
            json!({
                "success": false,
                "error": format!("Unknown tool: {}", tool_name)
            })
        }
    }
}