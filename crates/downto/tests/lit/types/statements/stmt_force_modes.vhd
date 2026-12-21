-- Force and release with explicit force modes (LRM 10.5.2.1): mode in on
-- a port of mode in, mode out on a port of mode out and on a signal. NVC
-- 1.23.1 accepts these; GHDL 6.1.0 does not parse a force mode.
-- RUN: downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e(a) architecture t.vhd
-- CHECK-NOT: error
-- FILE: t.vhd
entity e is
  port (i : in bit; o : out bit);
end;
architecture a of e is
  signal s : bit;
begin
  process
  begin
    i <= force in '1';
    i <= release in;
    o <= force out '1';
    o <= release out;
    s <= force out '0';
    s <= release;
    wait;
  end process;
end;
