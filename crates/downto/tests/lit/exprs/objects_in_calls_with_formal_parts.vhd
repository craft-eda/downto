-- A call with a formal part that is no simple name stays open, but the names
-- of objects and of their parts in it have one type in every context (LRM 8.1,
-- 12.5) and are typed; an operator or a literal in it has not.
-- RUN: downto exprs t.vhd | FileCheck %s
-- CHECK: pv(p(0) => v(n), p(1) => r.f and '1', o => k) : deferred (formal)
-- CHECK: v(n) : std.standard.bit
-- CHECK: v : std.standard.bit_vector
-- CHECK: n : std.standard.integer
-- CHECK: r.f and '1' : deferred (formal)
-- CHECK: r.f : std.standard.bit
-- CHECK: '1' : deferred (formal)
-- CHECK: k : std.standard.bit
-- CHECK-NOT: error
-- FILE: t.vhd
entity e is end entity;
architecture x of e is
  type rec is record f : bit; end record;
  signal v : bit_vector(0 to 7);
  signal n : natural;
  signal r : rec;
  procedure pv (p : in bit_vector(0 to 1); o : out bit) is begin o := p(0) and p(1); end procedure;
begin
  process
    variable k : bit;
  begin
    pv(p(0) => v(n), p(1) => r.f and '1', o => k);
    wait;
  end process;
end architecture;
