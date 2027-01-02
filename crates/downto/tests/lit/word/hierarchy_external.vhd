-- A generate statement whose condition the design does not know can hold an
-- external name, which can denote `s` in the unit above (LRM 8.7), so where a
-- source has one, the driver of `s` is refused (WS-2).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 2
-- CHECK-NEXT: downto-design 6
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.mid(rtl)
-- CHECK: unit 1: work.top(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: refused (activity) at t.vhd:{{[0-9.]+}}: the design has something it does not know, which can read the activity of s
-- CHECK-NEXT: without item: s
-- CHECK-NEXT: sources of a: unknown; unresolved
-- CHECK-NEXT: sources of b: unknown; unresolved
-- CHECK-NEXT: sources of z: instance 0 connection 1, unknown; unresolved
-- CHECK-NEXT: sources of s: process 0, unknown; unresolved
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: the value of constant on_file is not evaluated (file) (in work.mid(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: what generate statement g generates is not evaluated (file) (in work.mid(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0717]: the driver of s has no item: the design has something it does not know, which can read the activity of s (in work.top(rtl))
-- FILE: t.vhd
entity model is port (p : in bit; o : out bit); end entity;
architecture rtl of model is
begin
  process (p) begin
    if << signal .top.s : bit >>'active then o <= '1'; end if;
  end process;
end architecture;
use std.textio.all;
entity mid is port (p : in bit; o : out bit); end entity;
architecture rtl of mid is
  impure function given return boolean is
    file f : text open read_mode is "given.txt";
    variable l : line;
    variable v : boolean;
  begin
    readline(f, l);
    read(l, v);
    return v;
  end function;
  constant on_file : boolean := given;
begin
  g : if on_file generate
    m : entity work.model port map (p, o);
  end generate;
end architecture;
entity top is
  generic (n : integer := 2);
  port (a, b : in bit; z : out bit);
end entity;
architecture rtl of top is
  signal s : bit;
begin
  s <= a when n = 2 else b;
  m : entity work.mid port map (b, z);
end architecture;
