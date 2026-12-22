-- The actuals of the generic map of a binding indication that names an
-- entity, in a configuration specification or a component configuration,
-- are expressions evaluated where the binding indication appears: a local
-- generic of the component, a constant of a package the configuration uses,
-- or any other globally static expression (LRM 7.3.2.1, 7.3.2.2, 14.5.2).
-- The generic map of an incremental binding indication rebinds a generic
-- of the entity of the primary binding with such an expression too
-- (7.3.2.1).
-- RUN: downto elab --top work.cfg t.vhd | FileCheck %s
-- CHECK: top: work.top(rtl) [configuration cfg]
-- CHECK-NEXT:   signal s4 : bit_vector(3 downto 0)
-- CHECK-NEXT:   signal s8 : bit_vector(7 downto 0)
-- CHECK-NEXT:   signal s16 : bit_vector(15 downto 0)
-- CHECK-NEXT:   u0: work.leaf(a) [component leaf]
-- CHECK-NEXT:     generic w : positive = 4
-- CHECK-NEXT:     generic name : string(1 to 11) = "incremental" (1 to 11)
-- CHECK-NEXT:     port d : in bit_vector(3 downto 0)
-- CHECK-NEXT:   u1: work.leaf(a) [component leaf]
-- CHECK-NEXT:     generic w : positive = 8
-- CHECK-NEXT:     generic name : string(1 to 3) = "cfg" (1 to 3)
-- CHECK-NEXT:     port d : in bit_vector(7 downto 0)
-- CHECK-NEXT:   u2: work.leaf(a) [component leaf]
-- CHECK-NEXT:     generic w : positive = 16
-- CHECK-NEXT:     generic name : string(1 to 1) = "x" (1 to 1)
-- CHECK-NEXT:     port d : in bit_vector(15 downto 0)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package consts is
  constant wide : positive := 16;
end package;
entity leaf is
  generic (w : positive := 1; name : string := "x");
  port (d : in bit_vector(w - 1 downto 0));
end entity;
architecture a of leaf is
begin
end architecture;
use work.consts.all;
entity top is
end entity;
architecture rtl of top is
  component leaf is
    generic (w : positive := 2);
    port (d : in bit_vector(w - 1 downto 0));
  end component;
  signal s4 : bit_vector(3 downto 0);
  signal s8 : bit_vector(7 downto 0);
  signal s16 : bit_vector(15 downto 0);
  for u0 : leaf use entity work.leaf(a) generic map (w => 4, name => "spec");
begin
  u0 : leaf generic map (w => 4) port map (d => s4);
  u1 : leaf generic map (w => 8) port map (d => s8);
  u2 : leaf generic map (w => 16) port map (d => s16);
end architecture;
use work.consts.all;
configuration cfg of top is
  for rtl
    for u0 : leaf
      generic map (name => "incremental");
    end for;
    for u1 : leaf
      use entity work.leaf(a) generic map (w => w, name => "c" & "fg");
    end for;
    for u2 : leaf
      use entity work.leaf(a) generic map (w => wide);
    end for;
  end for;
end configuration;
