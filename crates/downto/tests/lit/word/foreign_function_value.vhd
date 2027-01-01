-- An item does not carry the value that the VHDL body of a foreign function would give:
-- the function is implemented elsewhere (WS-2, LRM 4.3, 14.6).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 1
-- CHECK-NEXT: downto-design 6
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK-NEXT: unit 0: work.top(rtl)
-- CHECK: unknown 0: the value of constant foreign_value: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the value of constant foreign_value is not evaluated (call) (in work.top(rtl))
-- CHECK-NEXT: port q : out type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port r : out type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: constant foreign_value : type 0 = unknown 0 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: constant value : type 0 = 2 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: the design does not know the value of constant foreign_value
-- CHECK-NEXT: without item: q
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: assign r : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: 2
-- CHECK-NEXT: sources of q: process 0, unknown; unresolved
-- CHECK-NEXT: sources of r: item 0, unknown; unresolved
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: the value of constant foreign_value is not evaluated (call) (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of q has no item: the design does not know the value of constant foreign_value (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: note: DT0600: the value of constant foreign_value is not evaluated (call) (in work.top(rtl))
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
