-- Two statements of one label are an error (LRM 12.3), and the names each
-- declares are those of its own block: the design tells them apart by the
-- place of the label among those of one name.
-- RUN: not downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: type 0: t = work.top(rtl).b.t enumeration (one, two) range one to two
-- CHECK-NEXT: type 1: t = work.top(rtl).b#2.t enumeration (one, two) range one to two
-- CHECK-NEXT: type 2: t = work.top(rtl).g.<alternative #0>.t enumeration (one, two) range one to two
-- CHECK-NEXT: type 3: t = work.top(rtl).g#2.<alternative #0>.t enumeration (one, two) range one to two
-- CHECK-NEXT: block 1 b in 0: block at
-- CHECK-NEXT: signal s : type 0, unresolved at
-- CHECK-NEXT: block 2 b in 0: block at
-- CHECK-NEXT: signal s : type 1, unresolved at
-- CHECK-NEXT: block 3 g in 0: alternative 0 at
-- CHECK-NEXT: signal s : type 2, unresolved at
-- CHECK-NEXT: block 4 g in 0: alternative 0 at
-- CHECK-NEXT: signal s : type 3, unresolved at
-- CHECK: t.vhd:{{[0-9.]+}}: error[DT0216]: b is already declared in this declarative region
-- CHECK: t.vhd:{{[0-9.]+}}: error[DT0216]: g is already declared in this declarative region
-- FILE: t.vhd
entity top is
end entity;
architecture rtl of top is
begin
  b : block
    type t is (one, two);
    signal s : t;
  begin
  end block;
  b : block
    type t is (one, two);
    signal s : t;
  begin
  end block;
  g : if true generate
    type t is (one, two);
    signal s : t;
  begin
  end generate;
  g : if true generate
    type t is (one, two);
    signal s : t;
  begin
  end generate;
end architecture;
