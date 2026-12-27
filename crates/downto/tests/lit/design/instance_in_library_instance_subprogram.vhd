-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.top(rtl)
-- CHECK: type 0: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 1: std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: port i : in type 0, unresolved at
-- CHECK-NEXT: port o : out type 0, unresolved at
-- CHECK-NEXT: global 0 work.pi.gs : type 0, unresolved = 1 at
-- CHECK-NEXT: process in block 0: assignment on nothing at
-- CHECK-NEXT: global 0 <= 100
-- CHECK-NEXT: process in block 0: process on list i, global 0 at
-- CHECK-NEXT: o <= subprogram 1(i) : type 0
-- CHECK-NEXT: subprogram 0: impure function work.pi(body).outer[std.standard.integer return std.standard.integer].l1.lf[std.standard.integer return std.standard.integer] return type 0 in subprogram 1 at
-- CHECK-NEXT: parameter a : constant in type 0 at
-- CHECK-NEXT: return value ((a + y) + global 0) : type 1
-- CHECK-NEXT: subprogram 1: impure function work.pi.outer[std.standard.integer return std.standard.integer] return type 0 at
-- CHECK-NEXT: parameter n : constant in type 0 at
-- CHECK-NEXT: constant y of work.pi(body).outer[std.standard.integer return std.standard.integer].l1 : type 0 = 7 at
-- CHECK-NEXT: return value subprogram 0(n) : type 0

-- FILE: t.vhd
package gp is
  generic (w : natural);
  signal gs : integer := 1;
  impure function outer(n : integer) return integer;
end package;
package body gp is
  impure function outer(n : integer) return integer is
    package lp is
      generic (y : integer);
      impure function lf(a : integer) return integer;
    end package;
    package body lp is
      impure function lf(a : integer) return integer is begin return a + y + gs; end;
    end package body;
    package l1 is new lp generic map (y => 7);
  begin
    return l1.lf(n);
  end;
end package body;
package pi is new work.gp generic map (w => 3);
entity top is port (i : in integer; o : out integer); end entity;
architecture rtl of top is
begin
  work.pi.gs <= 100;
  process (i, work.pi.gs) begin o <= work.pi.outer(i); end process;
end architecture;
