-- The signature after an attribute prefix matches exactly one visible
-- subprogram (LRM 8.6, 4.5.3); both reference tools reject one that
-- matches none.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: 116..148 f [real return real]'simple_name : error
-- CHECK-NEXT: t.vhd:116..148: error[DT0330]: no visible subprogram or enumeration literal f matches the signature
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  function f (x : integer) return integer;
  function f (x : bit) return bit;
  constant n : string := f [real return real]'simple_name;
end;
