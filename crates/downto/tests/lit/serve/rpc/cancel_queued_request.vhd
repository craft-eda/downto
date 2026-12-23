-- A request that a later queued message cancels before the server starts
-- it is answered with the cancellation error. Here every message arrives
-- before the first is handled, so the cancellations of requests 1 and 2
-- both arrive in time. A cancellation of an unknown id gets no reply.
-- Requests are answered in the order they arrive.
-- RUN: downto serve session | FileCheck %s
-- CHECK: reply "init"
-- CHECK-NEXT: error 1 -32800 Request cancelled
-- CHECK-NEXT: error 2 -32800 Request cancelled
-- CHECK-NEXT: reply "three" null
-- CHECK-NEXT: reply 4 null
-- CHECK-NEXT: status 0
-- CHECK-NEXT: batch agrees
-- FILE: session
initialize
request 1 textDocument/definition {"textDocument":{"uri":"file:///work/x.vhd"},"position":{"line":0,"character":0}}
request 2 textDocument/definition {"textDocument":{"uri":"file:///work/x.vhd"},"position":{"line":0,"character":0}}
cancel 1
request "three" textDocument/definition {"textDocument":{"uri":"file:///work/x.vhd"},"position":{"line":0,"character":0}}
cancel 2
cancel 77
request 4 shutdown
send {"method":"exit"}
