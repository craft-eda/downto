-- An instance beyond the limit on instances is not in the design, but it is in the
-- source: one of an architecture with the attribute FOREIGN refuses the driver of
-- `s` too (WS-2, DS-14).
-- RUN: not downto word --top work.top --max-instances 2 t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 1
-- CHECK-NEXT: downto-design 5
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.mid(rtl)
-- CHECK: unit 1: work.top(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: refused (activity) at t.vhd:{{[0-9.]+}}: the design has something it does not know, which can read the activity of s
-- CHECK-NEXT: without item: s
-- CHECK-NEXT: not yet emitted: sources of signals (WS-10)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0435]: this instance is beyond the limit of 2 instances (in instance :top:m:m)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0717]: the driver of s has no item: the design has something it does not know, which can read the activity of s (in work.top(rtl))
-- FILE: t.vhd
entity model is port (p : in bit; o : out bit); end entity;
architecture c of model is
  attribute foreign of c : architecture is "lib model";
begin
end architecture;
entity mid is port (p : in bit; o : out bit); end entity;
architecture rtl of mid is
begin
  m : entity work.model port map (p, o);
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
