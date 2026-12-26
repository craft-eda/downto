-- A full declaration of another type than that of the deferred constant is
-- an error (LRM 4.8), as is a deferred constant without a type. The constant
-- does not take the subtype or value of the full declaration: they are
-- unknown because of the error.
-- RUN: not downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK: unit 0: work.top(a)
-- CHECK: type 0: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: unknown 0: the value of constant total: error, DT0221 at t.vhd:{{[0-9.]+}}: the subtype of constant total does not conform to its deferred declaration
-- CHECK-NEXT: unknown 1: the value of constant total: error, DT0206 at t.vhd:{{[0-9.]+}}: missing is not declared
-- CHECK-NEXT: constant total of work.top(a).h : type 0 = unknown 0 at
-- CHECK-NEXT: constant total of work.top(a).w : unknown 1 = unknown 1 at
-- CHECK: t.vhd:{{[0-9.]+}}: error[DT0221]: the subtype of constant total does not conform to its deferred declaration
-- CHECK: t.vhd:{{[0-9.]+}}: error[DT0221]: the subtype of constant total does not conform to its deferred declaration
-- CHECK: t.vhd:{{[0-9.]+}}: error[DT0206]: missing is not declared
-- CHECK: t.vhd:{{[0-9.]+}}: error[DT0221]: the subtype of constant total does not conform to its deferred declaration
-- FILE: t.vhd
package g is
  constant total : natural;
end package;
package body g is
  type list is array (1 to 2) of natural;
  constant total : list := (1, 2);
end package body;
entity top is
end entity;
architecture a of top is
  package h is
    constant total : natural;
  end package;
  package body h is
    type list is array (1 to 2) of natural;
    constant total : list := (1, 2);
  end package body;
  package w is
    constant total : missing;
  end package;
  package body w is
    type list is array (1 to 2) of natural;
    constant total : list := (1, 2);
  end package body;
begin
end architecture;
