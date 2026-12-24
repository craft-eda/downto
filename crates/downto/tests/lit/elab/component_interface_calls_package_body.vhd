-- The elaboration of a component declaration has no effect (LRM 14.4.2.8): its
-- interface is elaborated with each instance (14.5.4), when the body of the
-- package that declares it, or the body of a function declared after it in
-- an architecture, is elaborated. So its defaults and subtypes may call those
-- functions: n = 2 + 1 = 3 and x is 3 + 1 + 1 = 5 bits.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK-NEXT:   u: work.cm(a) [component cm]
-- CHECK-NEXT:     generic n : natural = 3
-- CHECK-NEXT:     port x : in bit_vector(4 downto 0)
-- CHECK-NEXT:   v: work.cm(a) [component cm]
-- CHECK-NEXT:     generic n : natural = 4
-- CHECK-NEXT:     port x : in bit_vector(8 downto 0)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  function gf(x : natural) return natural;
  component cm is
    generic (n : natural := gf(2));
    port (x : in bit_vector(gf(n) downto 0));
  end component;
end package;
package body p is
  function gf(x : natural) return natural is
  begin
    return x + 1;
  end function;
end package body;
entity cm is
  generic (n : natural := 1);
  port (x : in bit_vector);
end entity;
architecture a of cm is
begin
end architecture;
entity top is
end entity;
architecture a of top is
  function lf(x : natural) return natural;
  component cm is
    generic (n : natural := lf(2));
    port (x : in bit_vector(lf(n) downto 0));
  end component;
  function lf(x : natural) return natural is
  begin
    return x * 2;
  end function;
begin
  u : component work.p.cm port map (x => "00000");
  v : component cm port map (x => "000000000");
end architecture;
