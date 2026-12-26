-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.top(rtl)
-- CHECK: type 0: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 1: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 2: std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: port i : in type 0, unresolved at
-- CHECK-NEXT: port o : out type 0, unresolved at
-- CHECK-NEXT: constant w of work.top(rtl).pi : type 1 = 3 at
-- CHECK-NEXT: process in block 0: assignment on i at
-- CHECK-NEXT: o <= subprogram 1(i) : type 0
-- CHECK-NEXT: subprogram 0: function work.top(rtl).pi(body).outer[std.standard.integer return std.standard.integer].l1.lf[std.standard.integer return std.standard.integer] return type 0 in subprogram 1 at
-- CHECK-NEXT: parameter a : constant in type 0 at
-- CHECK-NEXT: return value ((a + y) + w) : type 2
-- CHECK-NEXT: subprogram 1: function work.top(rtl).pi.outer[std.standard.integer return std.standard.integer] return type 0 in block 0 at
-- CHECK-NEXT: parameter n : constant in type 0 at
-- CHECK-NEXT: constant y of work.top(rtl).pi(body).outer[std.standard.integer return std.standard.integer].l1 : type 0 = 7 at
-- CHECK-NEXT: return value subprogram 0(n) : type 0

-- FILE: t.vhd
entity top is port (i : in integer; o : out integer); end entity;
architecture rtl of top is
  package gp is
    generic (w : natural);
    function outer(n : integer) return integer;
  end package;
  package body gp is
    function outer(n : integer) return integer is
      package lp is
        generic (y : integer);
        function lf(a : integer) return integer;
      end package;
      package body lp is
        function lf(a : integer) return integer is begin return a + y + w; end;
      end package body;
      package l1 is new lp generic map (y => 7);
    begin
      return l1.lf(n);
    end;
  end package body;
  package pi is new gp generic map (w => 3);
begin
  o <= pi.outer(i);
end architecture;
