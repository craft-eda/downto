-- The default of a generic subprogram names a subprogram whose profile
-- conforms to the formal's (LRM 6.5.4, 4.10); half does. An instance
-- without an actual for f uses it, so d1.f returns integer. Both
-- reference tools accept it.
-- RUN: downto exprs t.vhd | FileCheck %s
-- CHECK: work.dp package t.vhd
-- CHECK-NEXT: work.fallback package t.vhd
-- CHECK-NEXT: work.u package t.vhd
-- CHECK-NEXT: 316..327 d1.f(4) + 1 : std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- CHECK-NEXT: 316..323 d1.f(4) : std.standard.integer via work.u.d1.f
-- CHECK-NEXT: 321..322 4 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 326..327 1 : std.standard.integer (from universal_integer)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package fallback is
  function half(x : integer) return integer;
  function flip(b : bit) return bit;
end package;
use work.fallback.all;
package dp is
  generic (function f(x : integer) return integer is half);
end package;
use work.fallback.all;
package u is
  package d1 is new work.dp;
  constant c : integer := d1.f(4) + 1;
end package;
