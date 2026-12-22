-- The default binding associates each local generic and port with a formal
-- of the same name (LRM 7.3.3): a local without such a formal is DT0442,
-- and one whose type, class or mode does not fit the formal DT0443 (LRM
-- 6.5.6.3 a to e: a local port of mode linkage is the actual of no formal
-- of mode in), each at the local's declaration. An instance whose binding
-- has an error is not elaborated.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   signal s : bit_vector(3 downto 0)
-- CHECK-NEXT:   signal r : bit
-- CHECK-NEXT:   u0: not elaborated
-- CHECK-NEXT: t.vhd:369..372: error[DT0443]: local generic flag of component leaf is of type bit, and generic flag of entity work.leaf of type boolean, so the default map aspect cannot associate them (LRM 7.3.3) (in instance :top:u0)
-- CHECK-NEXT: t.vhd:382..389: error[DT0442]: entity work.leaf has no generic extra, so the default map aspect cannot associate local generic extra of component leaf (LRM 7.3.3) (in instance :top:u0)
-- CHECK-NEXT: t.vhd:449..452: error[DT0443]: local port q of component leaf is of mode in, which cannot be the actual of port q of mode out of entity work.leaf, so the default map aspect cannot associate them (LRM 7.3.3, 6.5.6.3) (in instance :top:u0)
-- CHECK-NEXT: t.vhd:461..464: error[DT0443]: local port b of component leaf is of mode in, which cannot be the actual of port b of mode inout of entity work.leaf, so the default map aspect cannot associate them (LRM 7.3.3, 6.5.6.3) (in instance :top:u0)
-- CHECK-NEXT: t.vhd:487..490: error[DT0442]: entity work.leaf has no port stray, so the default map aspect cannot associate local port stray of component leaf (LRM 7.3.3) (in instance :top:u0)
-- CHECK-NEXT: t.vhd:504..507: error[DT0443]: local port l of component leaf is of mode linkage, which cannot be the actual of port l of mode in of entity work.leaf, so the default map aspect cannot associate them (LRM 7.3.3, 6.5.6.3) (in instance :top:u0)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity leaf is
  generic (w : positive; flag : boolean := false);
  port (d : in bit_vector(w - 1 downto 0); q : out bit; b : inout bit;
        need : in bit; u : out bit_vector; l : in bit := '1');
end entity;
architecture a of leaf is
begin
end architecture;
entity top is
end entity;
architecture rtl of top is
  component leaf is
    generic (w : positive; flag : bit; extra : natural := 0);
    port (d : in bit_vector(w - 1 downto 0); q : in bit; b : in bit;
          stray : in bit; l : linkage bit);
  end component;
  signal s : bit_vector(3 downto 0);
  signal r : bit;
begin
  u0 : leaf generic map (w => 4, flag => '0') port map (d => s, q => r, b => r, stray => r, l => r);
end architecture;
