#!/bin/sh

pattxt=./sample.d/pattern.grok.txt

input() {
	echo time:2026-03-05T01:31:50.012Z severity:WARN status:500 body:apt update failure
	echo time:2026-03-06T01:31:50.012Z severity:INFO status:200 body:apt update done
}

llm2pattern() {
	mkdir -p ./sample.d

	host=${OLLAMA_HTTP:-'http://127.0.0.1:11434/api/chat'}
	model=${LLM_MODEL:-'phi4-mini:3.8b'}
	model=${LLM_MODEL:-'lfm2:24b-a2b'}
	model=${LLM_MODEL:-'gemma3n:e4b'}
	model=${LLM_MODEL:-'mistral:7b'}
	model=${LLM_MODEL:-'granite3.3:8b'}
	model=${LLM_MODEL:-'ministral-3:8b'}
	model=${LLM_MODEL:-'granite4:7b-a1b-h'}

	jq \
		-n \
		--arg stream false \
		--arg model "${model}" \
		--arg sys "$(cat ./sample.d/system.prompt.md)" \
		--arg user "$(cat ./sample.d/user.prompt.md)" \
		'{
			model: $model,
			stream: ("true" == $stream),
			messages: [
				{role:"system", content:$sys},
				{role:"user", content:$user}
			],
		}' |
		curl \
			--show-error \
			--fail \
			--silent \
			--request POST \
			--data @- \
			"${host}" |
		jq \
			--raw-output \
			'.message.content' |
		tee "${pattxt}"
}

test -f "${pattxt}" || llm2pattern

ENV_GROK_PATTERN=$(cat "${pattxt}")

input |
	while read line; do
		echo original log line: "${line}"
		echo "${line}" |
			wasmtime \
				run \
				rs-grok-pattern-checker.wasm \
				--pattern="${ENV_GROK_PATTERN}" \
				--alias-only=true |
			bat --language=yaml
		echo
	done
