-- What a missing part of the hierarchy can observe where no source has an external
-- name or an architecture with the attribute FOREIGN: the signals of packages, and
-- those of the unit it is missing in with their nets, such as `t` and `z`. The
-- driver of `s` has its item: nothing that is missing can name `s` (WS-2). The
-- attribute `foreign` of the user says nothing.
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 2
-- CHECK-NEXT: downto-design 5
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.mid(rtl)
-- CHECK: unit 1: work.top(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: assign s : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: a
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (activity) at t.vhd:{{[0-9.]+}}: the design has something it does not know, which can read the activity of work.p.common
-- CHECK-NEXT: without item: work.p.common
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (activity) at t.vhd:{{[0-9.]+}}: the design has something it does not know, which can read the activity of t
-- CHECK-NEXT: without item: t
-- CHECK-NEXT: sources of s: item 0; unresolved
-- CHECK-NEXT: sources of t: process 2; unresolved
-- CHECK-NEXT: sources of u: instance 0 connection 1; unresolved
-- CHECK-NEXT: sources of work.p.common: process 1; unresolved
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: the value of constant on_file is not evaluated (file) (in work.mid(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: what generate statement g generates is not evaluated (file) (in work.mid(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0717]: the driver of work.p.common has no item: the design has something it does not know, which can read the activity of work.p.common (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0717]: the driver of t has no item: the design has something it does not know, which can read the activity of t (in work.top(rtl))
-- FILE: t.vhd
package p is
  signal common : bit;
end package;
use work.p.all;
entity model is port (p : in bit; o : out bit); end entity;
architecture c of model is
  attribute foreign : string;
  attribute foreign of c : architecture is "lib model";
begin
  process (p) begin
    if common'active then o <= '1'; end if;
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
  signal s, t, u : bit;
begin
  s <= a when n = 2 else b;
  work.p.common <= a when n = 2 else b;
  t <= a when n = 2 else b;
  m : entity work.mid port map (t, u);
end architecture;
