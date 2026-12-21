-- Passive entity statements: a concurrent assertion, a concurrent call of
-- a procedure that reads only, and a process calling such procedures; the
-- statements of an architecture need not be passive (LRM 3.2.4, 11.3).
-- NVC 1.23.1 and GHDL 6.1.0 accept it.
-- RUN: downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e(a) architecture t.vhd
-- CHECK-NOT: error
-- FILE: t.vhd
entity e is
  port (i : in bit; o : out bit);
  procedure check (signal x : in bit) is
  begin
    assert x = '0';
  end procedure;
  procedure deeper (signal x : in bit) is
  begin
    check(x);
  end procedure;
begin
  -- Passive statements: an assertion, calls of procedures that only
  -- read, directly and through another procedure, and a process.
  assert i = '0';
  check(i);
  process (i)
  begin
    deeper(i);
  end process;
end;
architecture a of e is
begin
  -- The statements of an architecture need not be passive.
  process
  begin
    o <= '1';
    wait;
  end process;
end;
