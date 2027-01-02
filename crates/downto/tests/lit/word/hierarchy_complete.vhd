-- An architecture with the attribute FOREIGN that is not elaborated says nothing
-- where no part of the hierarchy is missing: the drivers have their items. An
-- instance of a component that is bound to no design entity is no missing part, as
-- its elaboration has no effect (WS-2, LRM 14.5.4).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 2
-- CHECK-NEXT: downto-design 6
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.mid(rtl)
-- CHECK: unit 1: work.top(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: assign s : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: a
-- CHECK-NEXT: sources of z: instance 0 connection 1; unresolved
-- CHECK-NEXT: sources of s: item 0; unresolved
-- FILE: t.vhd
entity model is port (p : in bit; o : out bit); end entity;
architecture c of model is
  attribute foreign of c : architecture is "lib model";
begin
end architecture;
entity mid is port (p : in bit; o : out bit); end entity;
architecture rtl of mid is
  component cell is port (p : in bit; o : out bit); end component;
begin
  g : if false generate
    m : entity work.model port map (p, o);
  end generate;
  c : component cell port map (p, o);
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
