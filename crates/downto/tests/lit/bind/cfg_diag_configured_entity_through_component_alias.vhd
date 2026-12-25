-- A block configuration in a component configuration configures the entity
-- the instances are bound to (LRM 3.4.3), whichever names the component
-- configuration, the configuration specification and the instance use for
-- the component (LRM 6.6.1, 7.3.1): by default leaf for u1, and other for
-- u2 and u3. So a label of the other entity's architecture names no block
-- (LRM 3.4.2).
-- RUN: not downto bind t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:563..564: error[DT0206]: no block or generate statement labelled c
-- CHECK-NEXT: t.vhd:654..655: error[DT0206]: no block or generate statement labelled b
-- CHECK-NEXT: t.vhd:743..744: error[DT0206]: no block or generate statement labelled b
-- CHECK-NOT: error
-- FILE: t.vhd
entity leaf is
end entity;
architecture rtl of leaf is
begin
  b : block is
  begin
  end block;
end architecture;
entity other is
end entity;
architecture rtl of other is
begin
  c : block is
  begin
  end block;
end architecture;
entity top is
end entity;
architecture a of top is
  component leaf is
  end component;
  alias la is leaf;
  for u2 : la use entity work.other(rtl);
  for u3 : leaf use entity work.other(rtl);
begin
  u1 : la;
  u2 : leaf;
  u3 : la;
end architecture;
configuration cfg of top is
  for a
    for u1 : la
      for rtl
        for c
        end for;
      end for;
    end for;
    for u2 : leaf
      for rtl
        for b
        end for;
      end for;
    end for;
    for u3 : la
      for rtl
        for b
        end for;
      end for;
    end for;
  end for;
end configuration;
