-- The actuals of an incremental generic map are checked against the
-- generics of the entity of the primary binding (LRM 7.3.2.1): a value
-- outside the subtype of its generic (14.3.3.2), an actual of another type
-- (6.5.7), and a formal the entity does not have (6.5.7.1), each reported
-- once; an instance whose map names no formal is not elaborated.
-- RUN: not downto elab --top work.cfg t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl) [configuration cfg]
-- CHECK-NEXT:   signal s : bit
-- CHECK-NEXT:   u3: work.leaf(a) [component leaf]
-- CHECK-NEXT:     generic w : ?
-- CHECK-NEXT:     generic t : time = 1000000 fs
-- CHECK-NEXT:     port d : in bit
-- CHECK-NEXT:   u4: not elaborated
-- CHECK-NEXT: t.vhd:594..595: error[DT0400]: value 0 is outside the range 1 to 2147483647 of positive, as the value of generic w of the bound entity (LRM 14.3.3.2) (in instance :top:u3)
-- CHECK-NEXT: t.vhd:648..649: error[DT0219]: q is not a formal of entity work.leaf
-- CHECK-NEXT: t.vhd:661..665: error[DT0302]: expression of type boolean where type time is required
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity leaf is
  generic (w : positive := 1; t : time := 1 ns);
  port (d : in bit);
end entity;
architecture a of leaf is
begin
end architecture;
configuration leaf_cfg of leaf is
  for a
  end for;
end configuration;
entity top is
end entity;
architecture rtl of top is
  component leaf is
    generic (w : positive := 2);
    port (d : in bit);
  end component;
  signal s : bit;
  for u3, u4 : leaf use entity work.leaf(a);
begin
  u3 : leaf port map (d => s);
  u4 : leaf port map (d => s);
end architecture;
configuration cfg of top is
  for rtl
    for u3 : leaf
      generic map (w => 0);
    end for;
    for u4 : leaf
      generic map (q => 0, t => true);
    end for;
  end for;
end configuration;
