-- A port of the root has no actual to take an open index range from (LRM
-- 5.3.2.2, 14.2). The range is unknown with its reason, the rest of the
-- subtype stays known, and a warning says so (DS-4, DS-12). A generic takes
-- its range from its value, and a port constrained by one is known.
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.top(rtl)
-- CHECK:   type [[OPEN:[0-9]+]]: bit_vector = std.standard.bit_vector array (type {{[0-9]+}} range unknown 0) of type
-- CHECK:   unknown 0: unconstrained, DT0600: port open_port leaves an index range open that no actual gives (LRM 5.3.2.2, 14.2) (in work.top(rtl)) at t.vhd:87..96
-- CHECK-NEXT:   generic image : type {{[0-9]+}} = "101" (0 to 2) at
-- CHECK-NEXT:   port open_port : in type [[OPEN]], unresolved at t.vhd:87..96
-- CHECK-NEXT:   port sized : in type {{[0-9]+}}, unresolved at
-- CHECK: t.vhd:87..96: warning[DT0600]: port open_port leaves an index range open that no actual gives (LRM 5.3.2.2, 14.2) (in work.top(rtl))
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity top is
  generic (
    image : bit_vector := "101");
  port (
    open_port : in bit_vector;
    sized     : in bit_vector(image'range));
end entity;
architecture rtl of top is
begin
end architecture;
