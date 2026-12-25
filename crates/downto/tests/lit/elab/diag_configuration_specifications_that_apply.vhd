-- Which specifications apply to an instance (LRM 7.3.1): one that lists its
-- label twice applies once; one for others that stands before a list with
-- the label applies too, so that the list, which is misplaced (DT0391),
-- binds the instance again (DT0445); and one that lists the label of an
-- instance of another component (DT0218) does not bind it.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK-NEXT:   twice: block
-- CHECK-NEXT:     u1: work.oth(a) [component leaf]
-- CHECK-NEXT:   early: block
-- CHECK-NEXT:     u1: not elaborated
-- CHECK-NEXT:   wrong: block
-- CHECK-NEXT:     u1: work.leaf(a) [component leaf]
-- CHECK-NEXT: t.vhd:453..457: error[DT0391]: a configuration specification for `others` instances of component leaf comes before this one in the same declarative part, so it is not the last for that component (LRM 7.3.1)
-- CHECK-NEXT: t.vhd:453..457: error[DT0445]: this configuration specification binds instance u1 of component leaf, which a configuration specification before it binds already (LRM 7.3.1) (in instance :top:early:u1)
-- CHECK-NEXT: t.vhd:542..544: error[DT0218]: u1 is an instance of component leaf, not of component other
-- CHECK-NOT: error
-- FILE: t.vhd
entity leaf is end entity;
architecture a of leaf is begin end architecture;
entity oth is end entity;
architecture a of oth is begin end architecture;
entity top is end entity;
architecture a of top is
  component leaf is end component;
  component other is end component;
begin
  twice : block
    for u1, u1 : leaf use entity work.oth(a);
  begin
    u1 : leaf;
  end block;
  early : block
    for others : leaf use entity work.oth(a);
    for u1 : leaf use entity work.oth(a);
  begin
    u1 : leaf;
  end block;
  wrong : block
    for u1 : other use entity work.oth(a);
  begin
    u1 : leaf;
  end block;
end architecture;
