-- Under --arch=last the default binding takes the architecture analysed
-- last (LRM 7.3.3).
-- RUN: not downto elab --arch=last --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   signal s : bit
-- CHECK-NEXT:   u0: work.leaf(b) [component leaf]
-- CHECK-NEXT:     port d : in bit
-- CHECK-NEXT:   g(0): for generate
-- CHECK-NEXT:     constant i : integer = 0
-- CHECK-NEXT:     v: work.leaf(a) [component leaf]
-- CHECK-NEXT:       port d : in bit
-- CHECK-NEXT:     w: work.leaf(b) [component leaf]
-- CHECK-NEXT:       port d : in bit
-- CHECK-NEXT:   g(1): for generate
-- CHECK-NEXT:     constant i : integer = 1
-- CHECK-NEXT:     v: work.leaf(a) [component leaf]
-- CHECK-NEXT:       port d : in bit
-- CHECK-NEXT:     w: work.leaf(b) [component leaf]
-- CHECK-NEXT:       port d : in bit
-- CHECK-NEXT:   bad: block
-- CHECK-NEXT:     x: not elaborated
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
