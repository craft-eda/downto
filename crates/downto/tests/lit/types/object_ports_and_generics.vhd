-- Interface objects are typed by their subtype indications.
-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: generic work.e.n : std.standard.positive (base std.standard.integer)
-- CHECK-NEXT: port work.e.clk : std.standard.bit
-- CHECK-NEXT: port work.e.d : std.standard.bit_vector(n - 1 downto 0)
-- CHECK-NEXT: port work.e.q : std.standard.bit_vector(n - 1 downto 0)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is
  generic (n : positive := 4);
  port (
    clk : in bit;
    d : in bit_vector(n - 1 downto 0);
    q : out bit_vector(n - 1 downto 0));
end;
