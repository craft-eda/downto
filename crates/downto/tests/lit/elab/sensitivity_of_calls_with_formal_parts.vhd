-- A procedure call adds the actuals of its formals of mode in and inout to the
-- set of `all` (LRM 11.3), also where the formal part is an element, a slice
-- or a record element of the formal, or has a conversion (6.5.7.1), and where
-- the procedure is predefined. An actual of a formal of mode out drives its
-- signal by the same rule (4.2.2.3). Which procedure such formal parts call is
-- known where only one is visible; else the set has an unknown, as it has for
-- an operator in such a call.
-- RUN: downto elab --top work.e t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- CHECK:   elements: process
-- CHECK-NEXT:     sensitivity all: a, b, t
-- CHECK-NOT: ,
-- CHECK:   slices: process
-- CHECK-NEXT:     sensitivity all: v(0 to 1), n, t
-- CHECK-NOT: ,
-- CHECK:   fields: process
-- CHECK-NEXT:     sensitivity all: a, b
-- CHECK-NOT: ,
-- CHECK-NEXT:     drives y(0)
-- CHECK:   indexed_actual: process
-- CHECK-NEXT:     sensitivity all: v, n, b, t
-- CHECK-NOT: ,
-- CHECK:   converted: process
-- CHECK-NEXT:     sensitivity all: a, n
-- CHECK-NOT: ,
-- CHECK-NEXT:     variable k
-- CHECK-NEXT:     drives y(1)
-- CHECK:   signal_elements: process
-- CHECK-NEXT:     sensitivity all: a
-- CHECK-NOT: ,
-- CHECK-NEXT:     drives y(2 to 3)
-- CHECK:   only_out: process
-- CHECK-NEXT:     sensitivity all: v(0 to 1), t
-- CHECK-NOT: ,
-- CHECK:   operator: process
-- CHECK-NEXT:     sensitivity all: a, b, t, ?
-- CHECK-NOT: ,
-- CHECK:   in_called: process
-- CHECK-NEXT:     sensitivity all: a, b, t
-- CHECK-NOT: ,
-- CHECK:   written: process
-- CHECK-NEXT:     sensitivity all: a
-- CHECK-NOT: ,
-- CHECK:   overloaded: process
-- CHECK-NEXT:     sensitivity all: ?
-- CHECK-NOT: ,
-- CHECK:   concurrent: call
-- CHECK-NEXT:     sensitivity a, y(4), y(5)
-- CHECK-NOT: ,
-- CHECK-NEXT:     drives y(4 to 5)
-- CHECK-NOT: sensitivity
-- FILE: t.vhd
entity e is
  port (a, b : in bit; v : in bit_vector(0 to 7); y : buffer bit_vector(0 to 7));
end entity;
architecture x of e is
  type rec is record f, g : bit; end record;
  type bits is file of bit;
  signal n : natural;
  signal t : bit;
  procedure pv (p : in bit_vector(0 to 1); o : out bit) is begin o := p(0) and t; end procedure;
  procedure pr (p : in rec; signal o : out bit) is begin o <= p.f; end procedure;
  procedure ps (p : in bit; signal o : out bit_vector(0 to 1)) is begin o <= (p, p); end procedure;
  procedure pt (p : in bit_vector(0 to 1); o : out bit_vector(0 to 1)) is
  begin o := (t, t); end procedure;
  impure function to_bit (k : integer) return bit is begin
    assert n = 1;
    return '1';
  end function;
  procedure pc (p : in bit; signal o : out bit; k : out integer) is
  begin o <= p; k := 1; end procedure;
  procedure two (p : in bit_vector(0 to 1)) is begin null; end procedure;
  procedure two (p : in rec) is begin null; end procedure;
  procedure two (p : in string(1 to 2)) is begin null; end procedure;
  procedure outer is
    variable k : bit;
  begin
    pv(p(0) => a, p(1) => b, o => k);
  end procedure;
begin
  elements : process (all) variable k : bit; begin pv(p(0) => a, p(1) => b, o => k); end process;
  slices : process (all) variable k : bit; begin
    pv(p(0 to 1) => v(0 to 1), o => k);
    if n = 1 then null; end if;
  end process;
  fields : process (all) begin pr(p.f => a, p.g => b, o => y(0)); end process;
  indexed_actual : process (all) variable k : bit; begin
    pv(p(0) => v(n), p(1) => b, o => k);
  end process;
  converted : process (all) variable k : bit; begin
    pc(p => a, o => y(1), to_bit(k) => k);
  end process;
  signal_elements : process (all) begin ps(p => a, o(0) => y(2), o(1) => y(3)); end process;
  only_out : process (all) variable k, l : bit; begin
    pt(p => v(0 to 1), o(0) => k, o(1) => l);
  end process;
  operator : process (all) variable k : bit; begin
    pv(p(0) => a and b, p(1) => b, o => k);
  end process;
  in_called : process (all) begin outer; end process;
  written : process (all) file f : bits; begin write(f, a); end process;
  overloaded : process (all) begin two(p(0) => a, p(1) => b); end process;
  concurrent : ps(p => a, o(0) => y(4), o(1) => y(5));
end architecture;
