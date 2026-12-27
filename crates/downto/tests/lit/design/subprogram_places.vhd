-- A callee that the unit declares names the block that does, so there is one
-- for each block of a generate statement, with its constants (DS-6, DS-10, LRM
-- 14.5.3). One of the entity declarative part is of the outermost block.
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.top(rtl)
-- CHECK: type 0: positive = std.standard.integer range 1 to 2147483647
-- CHECK-NEXT: type 1: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 2: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 3: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 4: std.standard.bit_vector array (type 1 range 1 to 2) of type 3
-- CHECK-NEXT: type 5: std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 6: std.standard.integer range 0 to 3
-- CHECK-NEXT: type 7: std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 8: std.standard.integer range 0 to 6
-- CHECK-NEXT: generic g : type 0 = 3 at
-- CHECK-NEXT: port i : in type 1, unresolved at
-- CHECK-NEXT: port o : out type 2, unresolved at
-- CHECK-NEXT: signal s : type 4, unresolved at
-- CHECK-NEXT: block 1 each in 0: for generate, k : type 5 = 1 at
-- CHECK-NEXT: constant size : type 0 = 3 at
-- CHECK-NEXT: signal r : type 6, unresolved at
-- CHECK-NEXT: block 2 each in 0: for generate, k : type 5 = 2 at
-- CHECK-NEXT: constant size : type 0 = 6 at
-- CHECK-NEXT: signal r : type 8, unresolved at
-- CHECK-NEXT: block 3 one in 0: alternative 0 at
-- CHECK-NEXT: signal b : type 3, unresolved at
-- CHECK-NEXT: block 4 inner in 3: block at
-- CHECK-NEXT: signal c : type 3, unresolved at
-- CHECK-NEXT: process in block 0: assignment on i at
-- CHECK-NEXT: o <= subprogram 0(i) : type 2
-- CHECK-NEXT: process in block 1: call on r, s(1), i at
-- CHECK-NEXT: call subprogram 1(r, s(1), i)
-- CHECK-NEXT: process in block 2: call on r, s(2), i at
-- CHECK-NEXT: call subprogram 2(r, s(2), i)
-- CHECK-NEXT: process in block 3: assignment on nothing at
-- CHECK-NEXT: b <= subprogram 3(1) : type 3
-- CHECK-NEXT: process in block 4: call on nothing at
-- CHECK-NEXT: call subprogram 4(c)
-- CHECK-NEXT: subprogram 0: function work.top.twice[std.standard.integer return std.standard.integer] return type 2 in block 0 at
-- CHECK-NEXT: parameter x : constant in type 2 at
-- CHECK-NEXT: return value ((x * 2) + 3) : type 5
-- CHECK-NEXT: subprogram 1: procedure work.top(rtl).each.step[std.standard.integer, std.standard.bit, std.standard.integer] in block 1 at
-- CHECK-NEXT: parameter x : signal out type 2 at
-- CHECK-NEXT: parameter y : signal out type 3 at
-- CHECK-NEXT: parameter n : constant in type 1 at
-- CHECK-NEXT: variable next_one : type 6 = (n mod 3) at
-- CHECK-NEXT: x <= next_one
-- CHECK-NEXT: y <= '1'
-- CHECK-NEXT: subprogram 2: procedure work.top(rtl).each.step[std.standard.integer, std.standard.bit, std.standard.integer] in block 2 at
-- CHECK-NEXT: parameter x : signal out type 2 at
-- CHECK-NEXT: parameter y : signal out type 3 at
-- CHECK-NEXT: parameter n : constant in type 1 at
-- CHECK-NEXT: variable next_one : type 8 = (n mod 6) at
-- CHECK-NEXT: x <= next_one
-- CHECK-NEXT: y <= '0'
-- CHECK-NEXT: subprogram 3: impure function work.top(rtl).one.<alternative #0>.pick[std.standard.integer return std.standard.bit] return type 3 in block 3 at
-- CHECK-NEXT: parameter x : constant in type 2 at
-- CHECK-NEXT: return value s(x)
-- CHECK-NEXT: subprogram 4: procedure work.top(rtl).one.<alternative #0>.inner.copy[std.standard.bit] in block 4 at
-- CHECK-NEXT: parameter d : signal out type 3 at
-- CHECK-NEXT: d <= (subprogram 3(2) and b) : type 7
-- FILE: t.vhd
entity top is
  generic (g : positive := 3);
  port (i : in natural; o : out integer);
  function twice(x : integer) return integer is
  begin
    return x * 2 + g;
  end function;
end entity;
architecture rtl of top is
  signal s : bit_vector(1 to 2);
begin
  o <= twice(i);
  each : for k in 1 to 2 generate
    constant size : positive := k * g;
    signal r : integer range 0 to size;
    procedure step(signal x : out integer; signal y : out bit; n : natural) is
      variable next_one : integer range 0 to size := n mod size;
    begin
      x <= next_one;
      y <= bit'val(k mod 2);
    end procedure;
  begin
    step(r, s(k), i);
  end generate;
  one : if g > 2 generate
    impure function pick(x : integer) return bit is
    begin
      return s(x);
    end function;
    signal b : bit;
  begin
    b <= pick(1);
    inner : block is
      signal c : bit;
      procedure copy(signal d : out bit) is
      begin
        d <= pick(2) and b;
      end procedure;
    begin
      copy(c);
    end block;
  end generate;
end architecture;
