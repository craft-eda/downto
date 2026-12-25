-- The declarations of a package declared in a block, in a block a generate
-- statement represents or in a process, and of its body, are elaborated with
-- it (LRM 14.4.2.1, 14.5.3), so they have the values of the generics and of
-- the generate parameter there, and a deferred constant has the value of its
-- full declaration (4.8): ap.d = w + 1 = 5 and gp.d = (w + i) * 2.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK-NEXT:   generic w : positive = 4
-- CHECK-NEXT:   signal s1 : bit_vector(0 to 4)
-- CHECK-NEXT:   signal s2 : bit_vector(0 to 5)
-- CHECK-NEXT:   signal s3 : t
-- CHECK-NEXT:   b: block
-- CHECK-NEXT:     signal s4 : bit_vector(0 to 4)
-- CHECK-NEXT:     signal s5 : bit_vector(0 to 5)
-- CHECK-NEXT:   g(0): for generate
-- CHECK-NEXT:     constant i : integer = 0
-- CHECK-NEXT:     signal s7 : bit_vector(0 to 8)
-- CHECK-NEXT:     signal s6 : bit_vector(0 to 4)
-- CHECK-NEXT:   g(1): for generate
-- CHECK-NEXT:     constant i : integer = 1
-- CHECK-NEXT:     signal s7 : bit_vector(0 to 10)
-- CHECK-NEXT:     signal s6 : bit_vector(0 to 5)
-- CHECK-NEXT:   p: process
-- CHECK-NEXT:     variable v : bit_vector(0 to 4)
-- CHECK-NEXT:     variable w : bit_vector(4 downto 0)
-- CHECK-NEXT:     variable x : bit_vector(0 to 15)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity top is
  generic (W : positive := 4);
end entity;
architecture a of top is
  package ap is
    constant C : natural := W;
    constant D : natural;
    subtype t is bit_vector(C downto 0);
  end package;
  package body ap is
    constant D : natural := C + 1;
  end package body;
  signal s1 : bit_vector(0 to ap.C);
  signal s2 : bit_vector(0 to ap.D);
  signal s3 : ap.t;
begin
  b : block
    signal s4 : bit_vector(0 to ap.C);
    signal s5 : bit_vector(0 to ap.D);
  begin
  end block;
  g : for i in 0 to 1 generate
    package gp is
      constant C : natural := W + i;
      constant D : natural;
    end package;
    package body gp is
      constant D : natural := C * 2;
    end package body;
    signal s7 : bit_vector(0 to gp.D);
    signal s6 : bit_vector(0 to gp.C);
  begin
  end generate;
  p : process is
    variable v : bit_vector(0 to ap.C);
    variable w : bit_vector(ap.t'range);
    package pp is
      constant E : natural := ap.D * 3;
    end package;
    variable x : bit_vector(0 to pp.E);
  begin wait; end process;
end architecture;
