-- A local generic constant binds only a formal generic constant, and a
-- formal generic constant only a local one (LRM 7.3.3, 6.5.6.2): either
-- mismatch is DT0443. A local without a subtype indication is reported at
-- the instance.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   signal r : bit
-- CHECK-NEXT:   u0: not elaborated
-- CHECK-NEXT: t.vhd:296..300: error[DT0443]: local generic t of component leaf and generic t of entity work.leaf are not both constants, so the default map aspect cannot associate them (LRM 7.3.3) (in instance :top:u0)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity leaf is
  generic (t : natural := 1);
  port (q : out bit);
end entity;
architecture a of leaf is
begin
end architecture;
entity top is
end entity;
architecture rtl of top is
  component leaf is
    generic (type t);
    port (q : out bit);
  end component;
  signal r : bit;
begin
  u0 : leaf generic map (t => bit) port map (q => r);
end architecture;
