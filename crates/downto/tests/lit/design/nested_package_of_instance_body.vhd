-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.top(rtl)
-- CHECK: type 0: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 1: std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: port i : in type 0, unresolved at
-- CHECK-NEXT: port o : out type 0, unresolved at
-- CHECK-NEXT: constant n of work.top(rtl).o3 : type 0 = 3 at
-- CHECK-NEXT: constant d of work.top(rtl).o3(body).m : type 0 = 20 at
-- CHECK-NEXT: process in block 0: assignment on i at
-- CHECK-NEXT: o <= subprogram 1(i) : type 0
-- CHECK-NEXT: subprogram 0: function work.top(rtl).o3(body).m.own[std.standard.integer return std.standard.integer] return type 0 in block 0 at
-- CHECK-NEXT: parameter b : constant in type 0 at
-- CHECK-NEXT: variable v : type 0 = 20 at
-- CHECK-NEXT: return value (b + v) : type 1
-- CHECK-NEXT: subprogram 1: function work.top(rtl).o3.get[std.standard.integer return std.standard.integer] return type 0 in block 0 at
-- CHECK-NEXT: parameter a : constant in type 0 at
-- CHECK-NEXT: return value subprogram 0(a) : type 0

-- FILE: t.vhd
entity top is port (i : in integer; o : out integer); end entity;
architecture rtl of top is
  package outer is
    generic (n : integer);
    function get(a : integer) return integer;
  end package;
  package body outer is
    package mid is
      generic (d : integer);
      function own(b : integer) return integer;
    end package;
    package body mid is
      function own(b : integer) return integer is
        variable v : integer := d;
      begin
        return b + v;
      end;
    end package body;
    package m is new mid generic map (d => 20);
    function get(a : integer) return integer is begin return m.own(a); end;
  end package body;
  package o3 is new outer generic map (n => 3);
begin
  o <= o3.get(i);
end architecture;
