-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: subtype work.e(a).nibble : std.standard.bit_vector(3 downto 0)
-- CHECK-NEXT: variable work.e(a).process#1.v : work.e(a).nibble (base std.standard.bit_vector)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is end;
architecture a of e is
  subtype nibble is bit_vector(3 downto 0);
begin
  process
    variable v : nibble;
  begin
    wait;
  end process;
end;
