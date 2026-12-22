-- A configuration specification applies only to instances of its own
-- declarative region (LRM 7.3.1): one in a generated block binds the
-- instance there, and one outside does not, so the instances it misses
-- take the default binding, whose architecture follows the host policy
-- (DT0431 under --arch=sole). An architecture a specification names that
-- does not exist is DT0430 (LRM 14.4.3.3).
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   signal s : bit
-- CHECK-NEXT:   u0: work.leaf(b) [component leaf]
-- CHECK-NEXT:     port d : in bit
-- CHECK-NEXT:   g(0): for generate
-- CHECK-NEXT:     constant i : integer = 0
-- CHECK-NEXT:     v: work.leaf(a) [component leaf]
-- CHECK-NEXT:       port d : in bit
-- CHECK-NEXT:     w: not elaborated
-- CHECK-NEXT:   g(1): for generate
-- CHECK-NEXT:     constant i : integer = 1
-- CHECK-NEXT:     v: work.leaf(a) [component leaf]
-- CHECK-NEXT:       port d : in bit
-- CHECK-NEXT:     w: not elaborated
-- CHECK-NEXT:   bad: block
-- CHECK-NEXT:     x: not elaborated
-- CHECK-NEXT: t.vhd:479..483: error[DT0431]: entity work.leaf has architectures a, b; name one, since the most recently analysed one is not known here (LRM 7.3.3) (in instance :top:g(0):w)
-- CHECK-NEXT: t.vhd:479..483: error[DT0431]: entity work.leaf has architectures a, b; name one, since the most recently analysed one is not known here (LRM 7.3.3) (in instance :top:g(1):w)
-- CHECK-NEXT: t.vhd:564..573: error[DT0430]: entity work.leaf has no architecture missing (LRM 11.7.1) (in instance :top:bad:x)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity leaf is
  port (d : in bit);
end entity;
architecture a of leaf is
begin
end architecture;
architecture b of leaf is
begin
end architecture;
entity top is
end entity;
architecture rtl of top is
  component leaf is
    port (d : in bit);
  end component;
  signal s : bit;
  for all : leaf use entity work.leaf(b);
begin
  u0 : leaf port map (d => s);
  g : for i in 0 to 1 generate
    for v : leaf use entity work.leaf(a);
  begin
    v : leaf port map (d => s);
    w : leaf port map (d => s);
  end generate;
  bad : block is
    for x : leaf use entity work.leaf(missing);
  begin
    x : leaf port map (d => s);
  end block;
end architecture;
