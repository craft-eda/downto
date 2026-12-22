-- Not elaborated: a case generate statement whose expression is an alias of
-- a slice of a generic stays pending, without a diagnostic.
-- RUN: downto elab --top work.top t.vhd | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   generic sel : bit_vector(3 downto 0) = "0110" (3 downto 0)
-- CHECK-NEXT:   c: pending generate
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity top is
  generic (sel : bit_vector(3 downto 0) := "0110");
end entity;
architecture rtl of top is
  alias al : bit_vector(1 downto 0) is sel(1 downto 0);
begin
  c : case al generate
    when "00" | "01" =>
    when "10" | "11" =>
  end generate;
end architecture;
