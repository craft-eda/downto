-- A signature after an overloaded prefix selects one function (LRM 8.6);
-- both reference tools accept it.
-- RUN: downto exprs t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: 116..146 f [bit return bit]'simple_name : std.standard.string attribute simple_name
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  function f (x : integer) return integer;
  function f (x : bit) return bit;
  constant n : string := f [bit return bit]'simple_name;
end;
