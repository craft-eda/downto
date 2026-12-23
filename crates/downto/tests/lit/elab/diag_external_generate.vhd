-- A pathname element naming a for generate statement carries the value of
-- its parameter in parentheses, a globally static expression (LRM 8.7),
-- and the value selects one of the blocks the statement generates (LRM
-- 11.8, 14.5.3). An element without the value, a value outside the range
-- of the parameter and an element naming an if generate statement whose
-- condition generated no block each name no region and are reported once.
-- An if or case generate statement's element names its one block, also
-- after a label of the alternative.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   constant last : integer = 3
-- CHECK-NEXT:   g(0): for generate
-- CHECK-NEXT:     constant i : integer = 0
-- CHECK-NEXT:     signal s : bit
-- CHECK-NEXT:   g(1): for generate
-- CHECK-NEXT:     constant i : integer = 1
-- CHECK-NEXT:     signal s : bit
-- CHECK-NEXT:   g(2): for generate
-- CHECK-NEXT:     constant i : integer = 2
-- CHECK-NEXT:     signal s : bit
-- CHECK-NEXT:   g(3): for generate
-- CHECK-NEXT:     constant i : integer = 3
-- CHECK-NEXT:     signal s : bit
-- CHECK-NEXT:   off: if generate, no block
-- CHECK-NEXT:   yes: if generate, alternative alt
-- CHECK-NEXT:     signal s : bit
-- CHECK-NEXT:   c: case generate, alternative three
-- CHECK-NEXT:     signal s : bit
-- CHECK-NEXT:   b: block
-- CHECK-NEXT:     external signal .top.g.s : bit -> ?
-- CHECK-NEXT:     external signal .top.g(4).s : bit -> ?
-- CHECK-NEXT:     external signal .top.g(-1).s : bit -> ?
-- CHECK-NEXT:     external signal .top.off.s : bit -> ?
-- CHECK-NEXT:     external signal .top.g(0).s : bit -> :top:g(0):s
-- CHECK-NEXT:     external signal .top.g(3).s : bit -> :top:g(3):s
-- CHECK-NEXT:     external signal .top.yes.s : bit -> :top:yes:s
-- CHECK-NEXT:     external signal .top.c.s : bit -> :top:c:s
-- CHECK-NEXT: t.vhd:490..517: error[DT0460]: g at :top is a for generate statement, so its pathname element needs the value of its parameter (LRM 8.7) (in instance :top)
-- CHECK-NEXT: t.vhd:540..577: error[DT0460]: the index 4 of g is outside the range 0 to 3 of the generate parameter (LRM 8.7) (in instance :top)
-- CHECK-NEXT: t.vhd:598..629: error[DT0460]: the index -1 of g is outside the range 0 to 3 of the generate parameter (LRM 8.7) (in instance :top)
-- CHECK-NEXT: t.vhd:658..687: error[DT0459]: generate statement off at :top represents no block, so the pathname .top.off.s names no region (LRM 8.7) (in instance :top)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity top is
end entity;
architecture rtl of top is
  constant last : integer := 3;
begin
  g : for i in 0 to last generate
    signal s : bit;
  begin
  end generate;
  off : if false generate
    signal s : bit;
  begin
  end generate;
  yes : if alt : true generate
    signal s : bit;
  begin
  end generate;
  c : case last generate
    when three : 3 =>
      signal s : bit;
    begin
    end;
    when others =>
    begin
    end;
  end generate;
  b : block
    alias no_index is << signal .top.g.s : bit >>;
    alias outside is << signal .top.g(last + 1).s : bit >>;
    alias below is << signal .top.g(-1).s : bit >>;
    alias not_generated is << signal .top.off.s : bit >>;
    alias ok_first is << signal .top.g(0).s : bit >>;
    alias ok_static is << signal .top.g(last).s : bit >>;
    alias ok_if is << signal .top.yes.s : bit >>;
    alias ok_case is << signal .top.c.s : bit >>;
  begin
  end block;
end architecture;
