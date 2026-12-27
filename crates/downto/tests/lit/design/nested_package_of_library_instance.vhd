-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.top(rtl)
-- CHECK: type 0: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 1: std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: port o : out type 0, unresolved at
-- CHECK-NEXT: global 0 work.o3.m.s : type 0, unresolved = 1 at
-- CHECK-NEXT: process in block 0: assignment on nothing at
-- CHECK-NEXT: global 0 <= 100
-- CHECK-NEXT: process in block 0: process on list global 0 at
-- CHECK-NEXT: o <= subprogram 2() : type 0
-- CHECK-NEXT: subprogram 0: impure function work.o3.m(body).own[return std.standard.integer] return type 0 at
-- CHECK-NEXT: return value global 0
-- CHECK-NEXT: subprogram 1: impure function work.o3.m(body).i.sum[std.standard.integer return std.standard.integer] return type 0 at
-- CHECK-NEXT: parameter a : constant in type 0 at
-- CHECK-NEXT: return value (((a + 7) + global 0) + subprogram 0()) : type 1
-- CHECK-NEXT: subprogram 2: impure function work.o3.m.get[return std.standard.integer] return type 0 at
-- CHECK-NEXT: return value subprogram 1(1) : type 0

-- FILE: t.vhd
package outer is
  generic (n : integer);
  package mid is
    generic (d : integer);
    signal s : integer := 1;
    impure function get return integer;
    package inner is
      generic (e : integer);
      impure function sum(a : integer) return integer;
    end package;
  end package;
  package m is new mid generic map (d => 20 + n);
end package;
package body outer is
  package body mid is
    impure function own return integer is begin return s; end;
    package body inner is
      impure function sum(a : integer) return integer is
      begin
        return a + e + s + own;
      end;
    end package body;
    package i is new inner generic map (e => 7);
    impure function get return integer is begin return i.sum(1); end;
  end package body;
end package body;
package o3 is new work.outer generic map (n => 3);
entity top is port (o : out integer); end entity;
architecture rtl of top is
begin
  work.o3.m.s <= 100;
  process (work.o3.m.s) begin o <= work.o3.m.get; end process;
end architecture;
