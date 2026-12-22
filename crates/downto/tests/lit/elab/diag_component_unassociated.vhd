-- A formal the default binding leaves unassociated is open (LRM 7.3.3): a
-- generic needs a default (LRM 6.5.6.2), a port of mode in a default and
-- a port of another mode a fully constrained subtype (LRM 6.5.6.3); each
-- missing one is DT0444, with the instance's path. A formal with a default
-- takes it.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   signal s : bit_vector(3 downto 0)
-- CHECK-NEXT:   u0: work.leaf(a) [component leaf]
-- CHECK-NEXT:     generic w : ?
-- CHECK-NEXT:     generic flag : boolean = false
-- CHECK-NEXT:     port d : in ?
-- CHECK-NEXT:     port need : in bit
-- CHECK-NEXT:     port given : in bit
-- CHECK-NEXT:     port u : out ?
-- CHECK-NEXT:     port o : out bit
-- CHECK-NEXT: t.vhd:30..38: error[DT0444]: generic w has no actual in the binding of the component instance and no default (LRM 6.5.6.2, 7.3.3) (in instance :top:u0)
-- CHECK-NEXT: t.vhd:119..122: error[DT0444]: port need of mode in has no actual in the binding of the component instance and no default (LRM 6.5.6.3, 7.3.3) (in instance :top:u0)
-- CHECK-NEXT: t.vhd:163..173: error[DT0444]: port u of mode out has no actual in the binding of the component instance and a subtype that is not fully constrained (LRM 6.5.6.3, 7.3.3) (in instance :top:u0)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity leaf is
  generic (w : positive; flag : boolean := false);
  port (d : in bit_vector(w - 1 downto 0); need : in bit; given : in bit := '1';
        u : out bit_vector; o : out bit);
end entity;
architecture a of leaf is
begin
end architecture;
entity top is
end entity;
architecture rtl of top is
  component leaf is
    port (d : in bit_vector(3 downto 0));
  end component;
  signal s : bit_vector(3 downto 0);
begin
  u0 : leaf port map (d => s);
end architecture;
