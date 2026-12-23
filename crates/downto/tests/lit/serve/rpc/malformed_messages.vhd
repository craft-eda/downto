-- Malformed messages get JSON-RPC errors and the session goes on:
-- - a body that is not JSON: parse error, with a null id;
-- - a method that is not a string, or a version other than 2.0: invalid
--   request;
-- - a request before initialize: not initialized;
-- - parameters of the wrong shape: invalid params;
-- - an unknown method: method not found.
-- Responses from the client and malformed notifications get no reply.
-- RUN: downto serve session | FileCheck %s
-- CHECK: error null -32700 Parse error
-- CHECK-NEXT: error 1 -32600 Invalid request
-- CHECK-NEXT: error 2 -32600 Invalid request
-- CHECK-NEXT: error 3 -32002 Server not initialized
-- CHECK-NEXT: reply "init"
-- CHECK-NEXT: error 4 -32602 Invalid params
-- CHECK-NEXT: error 5 -32601 Method not found
-- CHECK-NEXT: error null -32600 Invalid request
-- CHECK-NEXT: error 6 -32600 Invalid request
-- CHECK-NEXT: reply 7 null
-- CHECK-NEXT: status 1
-- CHECK-NEXT: batch agrees
-- FILE: session
frame "Content-Length: 5\r\n\r\n{]}xx"
send {"id":1,"method":7}
send {"jsonrpc":"1.0","id":2,"method":"initialize"}
request 3 textDocument/definition {}
initialize
request 4 textDocument/definition {"textDocument":{"uri":"file:///work/x.vhd"},"position":{"line":-1,"character":0}}
request 5 workspace/unknown
send {"id":1.5,"method":"shutdown"}
request 6 initialize {}
send {"id":99,"result":null}
send {"method":"textDocument/didOpen","params":{"textDocument":{"uri":7}}}
send {"method":"textDocument/didChange","params":[]}
request 7 shutdown
