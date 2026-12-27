-- RUN: not downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.top(rtl)
-- CHECK: type 0: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: unknown 0: subprogram f: error, DT0218 at t.vhd:{{[0-9.]+}}: package gp is instantiated inside itself: in the instance its name denotes the instance, not an uninstantiated package (LRM 4.9)
-- CHECK-NEXT: port i : in type 0, unresolved at
-- CHECK-NEXT: port o : out type 0, unresolved at
-- CHECK-NEXT: process in block 0: assignment on i at
-- CHECK-NEXT: o <= subprogram 0(i) : type 0
-- CHECK-NEXT: subprogram 0: function work.top(rtl).p.h[std.standard.integer return std.standard.integer] return type 0 in block 0 at
-- CHECK-NEXT: parameter n : constant in type 0 at
-- CHECK-NEXT: return value unknown 0(n) : type 0
-- CHECK: t.vhd:{{[0-9.]+}}: error[DT0218]: package gp is instantiated inside itself: in the instance its name denotes the instance, not an uninstantiated package (LRM 4.9)
-- CHECK-NOT: error

-- FILE: t.vhd
entity top is port (i : in integer; o : out integer); end entity;
architecture rtl of top is
  package gp is
    generic (type t; type u);
    type vt is array (0 to 1) of t;
    function f(n : integer) return integer;
    function h(n : integer) return integer;
  end package;
  package body gp is
    function f(n : integer) return integer is
      variable x : vt;
    begin return n; end;
    function h(n : integer) return integer is
      package l is new gp generic map (t => vt, u => u);
    begin return l.f(n); end;
  end package body;
  package p is new gp generic map (t => bit, u => boolean);
begin
  o <= p.h(i);
end architecture;
