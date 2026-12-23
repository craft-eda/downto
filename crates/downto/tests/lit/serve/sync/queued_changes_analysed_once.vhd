-- Changes queued one after another are analysed once, after the last one,
-- and the buffer is published once at its last version. The intermediate
-- version 3 has an error that is never published.
-- RUN: downto serve session | FileCheck %s
-- CHECK: publish a.vhd v1 none
-- CHECK-NEXT: reply 1 null
-- CHECK-NEXT: publish a.vhd v4 none
-- CHECK-NEXT: status 1
-- CHECK-NEXT: batch agrees
-- FILE: session
initialize
open a.vhd
request 1 textDocument/definition {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":0,"character":0}}
edit a.vhd 1:49 1:50 "2"
edit a.vhd 1:49 1:50 ""
edit a.vhd 1:49 1:49 "3"
-- FILE: a.vhd
entity e is end;
architecture a of e is signal s : integer := 1 + 1; begin end;
