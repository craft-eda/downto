-- Two architectures may instantiate each other.
-- RUN: downto units e.vhd | FileCheck %s
-- CHECK: arch a1
-- CHECK-NEXT: deps work.e
-- CHECK-NEXT: binds work.e(a2)
-- CHECK-NEXT: arch a2
-- CHECK-NEXT: deps work.e
-- CHECK-NEXT: binds work.e(a1)
-- CHECK-NOT: error
-- FILE: e.vhd
entity e is
  generic (d : natural);
end;
architecture a1 of e is
begin
  g : if d > 0 generate
    u : entity work.e(a2) generic map (d => d - 1);
  end generate;
end;
architecture a2 of e is
begin
  g : if d > 0 generate
    u : entity work.e(a1) generic map (d => d - 1);
  end generate;
end;
