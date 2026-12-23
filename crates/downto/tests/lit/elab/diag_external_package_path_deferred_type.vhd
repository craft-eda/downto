-- The subtype of an external name must be of the type of the deferred
-- constant its package pathname denotes (LRM 8.7): DT0463, and the
-- constant that reads it has no value.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   constant z : ?
-- CHECK-NEXT:   external constant @work.px.k : bit -> ?
-- CHECK-NEXT: t.vhd:192..223: error[DT0463]: the subtype bit of the external name is not of the type of @work.px.k, integer (LRM 8.7) (in instance :top)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package px is
  constant k : integer;
end package;
package body px is
  constant k : integer := 7;
end package body;
entity top is
end entity;
architecture rtl of top is
  constant z : bit := << constant @work.px.k : bit >>;
begin
end architecture;
