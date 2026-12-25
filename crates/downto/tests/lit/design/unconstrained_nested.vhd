-- A port that leaves several index ranges open has one unknown, which each
-- of them names, and one warning. The ranges that are given are known, also
-- one that follows from a generic (DS-4, DS-12, LRM 5.3.2.2, 14.2).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.top(rtl)
-- CHECK:   type [[ME:[0-9]+]]: bit_vector = std.standard.bit_vector array (type {{[0-9]+}} range unknown 0) of type
-- CHECK-NEXT:   type [[M:[0-9]+]]: rows_t = work.kinds.rows_t array (type {{[0-9]+}} range unknown 0) of type [[ME]]
-- CHECK-NEXT:   type [[HE:[0-9]+]]: std.standard.bit_vector array (type {{[0-9]+}} range 3 downto 0) of type
-- CHECK-NEXT:   type [[H:[0-9]+]]: work.kinds.rows_t array (type {{[0-9]+}} range unknown 1) of type [[HE]]
-- CHECK-NEXT:   type [[GE:[0-9]+]]: bit_vector = std.standard.bit_vector array (type {{[0-9]+}} range unknown 2) of type
-- CHECK-NEXT:   type [[G:[0-9]+]]: work.kinds.rows_t array (type {{[0-9]+}} range 1 to 2) of type [[GE]]
-- CHECK-NEXT:   unknown 0: an index range of port m: unconstrained, DT0600 at
-- CHECK-NEXT:   unknown 1: an index range of port h: unconstrained, DT0600 at
-- CHECK-NEXT:   unknown 2: an index range of port g: unconstrained, DT0600 at
-- CHECK-NEXT:   generic width : type {{[0-9]+}} = 4 at
-- CHECK-NEXT:   port m : in type [[M]], unresolved at
-- CHECK-NEXT:   port h : in type [[H]], unresolved at
-- CHECK-NEXT:   port g : in type [[G]], unresolved at
-- CHECK: warning[DT0600]: an index range of port m is open, and no actual gives it (LRM 5.3.2.2, 14.2) (in work.top(rtl))
-- CHECK-NEXT: warning[DT0600]: an index range of port h is open, and no actual gives it (LRM 5.3.2.2, 14.2) (in work.top(rtl))
-- CHECK-NEXT: warning[DT0600]: an index range of port g is open, and no actual gives it (LRM 5.3.2.2, 14.2) (in work.top(rtl))
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package kinds is
  type rows_t is array (natural range <>) of bit_vector;
end package;
entity top is
  generic (
    width : positive := 4);
  port (
    m : in work.kinds.rows_t;
    h : in work.kinds.rows_t(open)(width - 1 downto 0);
    g : in work.kinds.rows_t(1 to 2)(open));
end entity;
architecture rtl of top is
begin
end architecture;
