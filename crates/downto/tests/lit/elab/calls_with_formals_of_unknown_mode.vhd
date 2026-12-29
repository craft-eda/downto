-- Typing leaves open which of several procedures a call with an element of a
-- formal is of (LRM 6.5.7.1), so the modes of the formals are not known. The
-- sensitivity clause of a concurrent call depends on them (11.4), as does the
-- set of `all` (11.3) and what is driven (4.2.2.3), so each is an unknown. The
-- procedures that fit here have formals of mode out. Actuals that name no
-- signal leave nothing open.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- CHECK: conc: call
-- CHECK-NEXT: sensitivity ?
-- CHECK-NEXT: drives ?
-- CHECK: proc: process
-- CHECK-NEXT: sensitivity all: ?
-- CHECK-NEXT: drives ?
-- CHECK: constants: call
-- CHECK: nested: process
-- CHECK-NEXT: sensitivity o1
-- CHECK-NEXT: drives ?
-- CHECK: other: call
-- CHECK-NEXT: sensitivity ?
-- CHECK-NEXT: drives ?
-- CHECK-NOT: error
-- FILE: t.vhd
entity top is
end entity;
architecture x of top is
  signal o1, o2, i1 : bit;
  procedure ot (signal p : out bit_vector(0 to 1)) is
  begin
    p <= "01";
  end procedure;
  procedure ot (signal p : out string(1 to 2)) is
  begin
    p <= "01";
  end procedure;
  procedure two (signal p : out bit_vector(0 to 1); i : bit) is
  begin
    p <= "01";
  end procedure;
  procedure two (signal p : out string(1 to 2); i : bit) is
  begin
    p <= "01";
  end procedure;
begin
  conc : ot(p(0) => o1, p(1) => o2);
  proc : process (all)
  begin
    ot(p(0) => o1, p(1) => o2);
  end process;
  constants : ot(p(0) => '1', p(1) => '0');
  nested : process (o1)
    procedure q is
    begin
      ot(p(0) => o1, p(1) => o2);
    end procedure;
  begin
    q;
  end process;
  other : two(p(0) => o1, p(1) => o2, i => i1);
end architecture;
