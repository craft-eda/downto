-- Closing a buffer that is not a project file removes it from the project.
-- Its diagnostics are cleared, and the buffers that used it are published
-- again: c.vhd loses the package it used.
-- RUN: downto serve session | FileCheck %s
-- CHECK: publish b.vhd v1 none
-- CHECK-NEXT: publish b.vhd v1 none
-- CHECK-NEXT: publish c.vhd v1 none
-- CHECK-NEXT: reply 1 null
-- CHECK-NEXT: publish b.vhd none
-- CHECK-NEXT: publish c.vhd v1
-- CHECK-NEXT: 0:9-0:10 error DT0202 no design unit work.p
-- CHECK-NEXT: status 1
-- CHECK-NEXT: batch agrees
-- FILE: session
initialize
open b.vhd
open c.vhd
request 1 textDocument/definition {"textDocument":{"uri":"file:///work/c.vhd"},"position":{"line":0,"character":0}}
close b.vhd
-- FILE: b.vhd
package p is constant n : integer := 2; end;
-- FILE: c.vhd
use work.p.all; entity e is constant m : integer := n; end;
