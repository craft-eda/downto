-- Sensitivity lists name signals that may be read (LRM 10.2, 11.3,
-- 6.5.2): ports of mode in, out and inout, elements of signals, signal
-- attributes that are signals, aliases of signals and signal parameters
-- of mode in and inout.
-- RUN: downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e(a) architecture t.vhd
-- CHECK-NOT: error
-- FILE: t.vhd
entity e is
  port (i : in bit; o : out bit; io : inout bit; v : in bit_vector(1 downto 0));
end;
architecture a of e is
  type rec is record f : bit; end record;
  signal s : bit;
  signal r : rec;
  alias sa : bit is s;
  procedure watch (signal x : in bit; signal y : inout bit) is
  begin
    wait on x, y;
  end procedure;
begin
  process (i, o, io, v(0), r.f, s'delayed, sa, s)
  begin
    null;
  end process;
  process
  begin
    wait on i, v, r;
  end process;
end;
