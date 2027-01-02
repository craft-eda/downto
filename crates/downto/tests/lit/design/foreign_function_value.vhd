-- The value of a constant that a foreign function gives is not known, whatever the VHDL
-- body of the function says (DS-10, LRM 4.3, 14.6).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-design 6
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK-NEXT: unit 0: work.top(rtl)
-- CHECK: unknown 0: the value of constant foreign_value: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the value of constant foreign_value is not evaluated (call) (in work.top(rtl))
-- CHECK-NEXT: port q : out type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port r : out type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: constant foreign_value : type 0 = unknown 0 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: constant value : type 0 = 2 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: process in block 0: assignment on nothing at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: q <= foreign_value
-- CHECK-NEXT: process in block 0: assignment on nothing at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: r <= 2
-- CHECK-NEXT: not yet emitted: attributes (DS-5)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: the value of constant foreign_value is not evaluated (call) (in work.top(rtl))
-- FILE: t.vhd
package p is
  function f(x : integer) return integer;
  attribute foreign of f : function is "lib f";
  function g(x : integer) return integer;
end package;
package body p is
  function f(x : integer) return integer is
  begin
    return x + 1;
  end function;
  function g(x : integer) return integer is
  begin
    return x + 1;
  end function;
end package body;
entity top is
  port (q, r : out integer);
end entity;
architecture rtl of top is
  constant foreign_value : integer := work.p.f(1);
  constant value : integer := work.p.g(1);
begin
  q <= foreign_value;
  r <= value;
end architecture;
