-- At elaboration a deferred constant has the value of its full declaration
-- in the package body, elaborated before the hierarchy uses the package
-- (LRM 4.8, 6.4.2.2, 14.2, 14.4.2.9), so the bounds of a signal that read
-- it are known.
-- RUN: downto elab --format=facts --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: bounds :top s (0 to 3)
-- CHECK-NEXT: instance :top top(a)
-- CHECK-NEXT: scope :top
-- CHECK-NEXT: signal :top s
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package dp is
  constant K : integer_vector(0 to 2);
end package;
package body dp is
  constant K : integer_vector(0 to 2) := (1, 2, 3);
end package body;

entity top is end entity;
architecture a of top is
  signal s : bit_vector(0 to work.dp.K(2));
begin
end architecture;
