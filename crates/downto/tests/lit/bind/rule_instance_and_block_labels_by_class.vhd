-- An instantiation list names component instantiation statements and a block
-- specification names block or generate statements (LRM 7.3.1, 3.4.2); a
-- process label is neither. An entity aspect names an entity, not a component
-- (LRM 7.3.2.2). Duplicate labels are reported at the later label (LRM 12.1).
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: 380..381 v -> work.top(rtl).v[1]@label
-- CHECK: 436..437 p -> unresolved
-- CHECK: 191..192 p -> unresolved
-- CHECK: e.vhd:191..192: error[DT0206]: no component instantiation labelled p
-- CHECK: e.vhd:232..233: error[DT0218]: s denotes signal s, not a component
-- CHECK: e.vhd:259..260: error[DT0216]: v is already declared in this declarative region
-- CHECK: e.vhd:237..238: note: first declared here
-- CHECK: e.vhd:406..410: error[DT0218]: leaf denotes component leaf, not a design unit
-- CHECK: e.vhd:436..437: error[DT0206]: no block or generate statement labelled p
-- CHECK-NOT: error
-- FILE: e.vhd
entity leaf is
end entity;
architecture a of leaf is
begin
end architecture;
entity top is
end entity;
architecture rtl of top is
  signal s : bit;
  component leaf is
  end component;
  for p : leaf use open;
begin
  u : component s;
  v : component leaf;
  v : component leaf;
  p : process begin wait; end process;
end architecture;
configuration c of top is
  for rtl
    for v : leaf
      use entity leaf(a);
    end for;
    for p
    end for;
  end for;
end configuration;
