## Human feedback: Runpod

After the changes you've done, I tried running OMEN again.
I was able to input "Test" into the chat input (prompt input) in OMEN.
It again asked for "No model loaded, load?". I selected CANCEL. 

After this:

xsjprj1pa644ne[info]TypeError: 'NoneType' object is not callable\n
xsjprj1pa644ne[info]  File "/usr/local/lib/python3.10/dist-packages/vllm/v1/engine/async_llm.py", line 267, in shutdown\n
xsjprj1pa644ne[info]  File "/usr/local/lib/python3.10/dist-packages/vllm/v1/engine/async_llm.py", line 262, in __del__\n
xsjprj1pa644ne[info]Traceback (most recent call last):\n
xsjprj1pa644ne[info]Exception ignored in: <function AsyncLLM.__del__ at 0x7ab171736c20>\n
xsjprj1pa644ne[error]ERROR 04-15 21:56:48 [core_client.py:616] Engine core proc EngineCore_DP0 died unexpectedly, shutting down client.\n
xsjprj1pa644ne[warning](EngineCore_DP0 pid=422) (Worker pid=428) WARNING 04-15 21:56:47 [multiproc_executor.py:797] WorkerProc was terminated\n

Sadly you got rate limited during your investigations into the audit.log 

I decided to set MAX_WORKERS to 0, so that it will IDLE, which should not incur costs.
We've gone from 10$ to 6.25$ of credits. We can consider this runpod test a failure,
but I still want to get my moneys worth. 

For now the runpod is shut down / Idle. 

I've ran OMEN afterwards pointing to my local LLM instead...
