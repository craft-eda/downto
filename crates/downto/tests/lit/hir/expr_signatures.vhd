-- Signatures list parameter type marks and an optional return mark.
-- RUN: downto hir p.vhd | FileCheck %s
-- CHECK: work.p package p.vhd
-- CHECK-NEXT: 0 alias a is f [integer, bit return boolean]
-- CHECK-NEXT: 1 alias b is g []
-- CHECK-NEXT: 2 alias c is h [return integer]
-- CHECK-NEXT: 3 attribute u : integer
-- CHECK-NEXT: 4 attribute u of f[integer, bit return boolean] : function is 1
-- CHECK-NOT: {{[a-z]}}
-- FILE: p.vhd
package p is
  alias a is f [integer, bit return boolean];
  alias b is g [];
  alias c is h [return integer];
  attribute u : integer;
  attribute u of f [integer, bit return boolean] : function is 1;
end package;
