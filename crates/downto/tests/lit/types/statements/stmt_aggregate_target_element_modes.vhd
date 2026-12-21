-- Elements of aggregate targets that name objects of mode out, inout or
-- buffer, an architecture signal assigned in a process or in a procedure
-- declared in one, and signal parameters assigned in a procedure outside a
-- process (LRM 6.5.2, 10.5.2.2). NVC 1.23.1 and GHDL 6.1.0 accept it.
-- RUN: downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.m entity t.vhd
-- CHECK-NOT: error
-- FILE: t.vhd
entity m is
  port (i : in bit; o : out bit; b : buffer bit; io : inout bit);
end entity;
architecture a of m is
  signal s : bit_vector(0 to 2);
  signal t : bit;
  procedure pv(variable vi : inout bit; variable vo : out bit) is
    variable w : bit_vector(0 to 1);
  begin
    (vi, vo) := w;
  end procedure;
  procedure ps(signal si : inout bit; signal so : out bit) is
  begin
    (si, so) <= s(0 to 1);
  end procedure;
begin
  process
    procedure pp is
    begin
      (t, o) <= s(0 to 1);
    end procedure;
  begin
    (o, b, io) <= s;
    (t, o) <= s(0 to 1);
    wait;
  end process;
end architecture;
