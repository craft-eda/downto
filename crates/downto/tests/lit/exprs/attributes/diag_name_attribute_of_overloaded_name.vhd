-- The prefix of 'SIMPLE_NAME means what it means alone (LRM 8.6): a name
-- of two functions needs a signature. Both reference tools reject it.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: 116..129 f'simple_name : error
-- CHECK-NEXT: t.vhd:116..129: error[DT0330]: the prefix of attribute simple_name names 2 overloaded subprograms or enumeration literals; a signature must select one
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  function f (x : integer) return integer;
  function f (x : bit) return bit;
  constant n : string := f'simple_name;
end;
