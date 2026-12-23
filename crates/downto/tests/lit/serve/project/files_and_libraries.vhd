-- The project is the files named after the options, mapped to libraries
-- as the batch actions map them (LIB=PATH, otherwise work). When the
-- client says it is initialized, the server publishes the project files
-- that have diagnostics, without a version. A buffer opened on a project
-- file overlays it and keeps its library. Closing the buffer returns the
-- file to its text on disk, and the server publishes that text's
-- diagnostics again.
-- RUN: downto serve session util=b.vhd c.vhd | FileCheck %s
-- CHECK: reply "init"
-- CHECK-NEXT: publish c.vhd
-- CHECK-NEXT: 1:36-1:41 error DT0315 no visible operator "+" accepts universal_integer, character
-- CHECK-NEXT: publish c.vhd v1
-- CHECK-NEXT: 1:36-1:41 error DT0315 no visible operator "+" accepts universal_integer, character
-- CHECK-NEXT: reply 1 {"range":{"end":{"character":23,"line":0},"start":{"character":22,"line":0}},"uri":"file:///work/b.vhd"}
-- CHECK-NEXT: publish c.vhd v2 none
-- CHECK-NEXT: reply 2 null
-- CHECK-NEXT: publish c.vhd
-- CHECK-NEXT: 1:36-1:41 error DT0315 no visible operator "+" accepts universal_integer, character
-- CHECK-NEXT: status 1
-- CHECK-NEXT: batch agrees
-- FILE: session
initialize
open c.vhd
request 1 textDocument/definition {"textDocument":{"uri":"file:///work/c.vhd"},"position":{"line":1,"character":40}}
edit c.vhd 1:40 1:41 "character'pos(n)"
request 2 textDocument/definition {"textDocument":{"uri":"file:///work/c.vhd"},"position":{"line":9,"character":0}}
close c.vhd
-- FILE: b.vhd
package p is constant n : character := 'x'; end;
-- FILE: c.vhd
library util; use util.p.all;
entity e is constant m : integer := 2 + n; end;
