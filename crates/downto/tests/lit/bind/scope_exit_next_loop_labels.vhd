-- exit and next name an enclosing loop by its label (LRM 10.11, 10.12); loop
-- labels are implicitly declared in the enclosing process (LRM 11.3).
-- RUN: downto bind e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 42..43 e -> work.e@entity
-- CHECK-NEXT: 152..157 outer -> work.e(a).process#1.outer@label
-- CHECK-NEXT: 163..164 j -> work.e(a).process#1.outer.inner.j@loop-parameter
-- CHECK-NEXT: 167..168 i -> work.e(a).process#1.outer.i@loop-parameter
-- CHECK-NEXT: 183..188 inner -> work.e(a).process#1.inner@label
-- CHECK-NEXT: 194..195 j -> work.e(a).process#1.outer.inner.j@loop-parameter
-- CHECK-NOT: unresolved
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
begin
  process
  begin
    outer : for i in 0 to 3 loop
      inner : for j in 0 to 3 loop
        next outer when j = i;
        exit inner when j > 2;
      end loop inner;
    end loop outer;
    wait;
  end process;
end architecture;
