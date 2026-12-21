-- A procedure instance follows the uninstantiated procedure that typing
-- chose by the signature among homographs (LRM 4.4, 4.5.3): wi copies the
-- gw that waits, so a process with a sensitivity list cannot call it (LRM
-- 11.3), while wb copies the gw that does not. NVC 1.23.1 accepts it;
-- GHDL 6.1.0 reports the second gw as a second body and then fails.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:430..436: error[DT0338]: procedure wi, through procedure gw, contains a wait statement, which cannot be executed in a process with a sensitivity list (LRM 11.3)
-- CHECK-NOT: error
-- FILE: t.vhd
entity e is
end entity e;

architecture a of e is
  signal s : bit;

  procedure gw generic (n : natural) parameter (x : integer) is
  begin
    wait for n * 1 ns;
  end procedure;

  procedure gw generic (n : natural) parameter (x : bit) is
  begin
  end procedure;

  procedure wi is new gw [integer] generic map (n => 1);
  procedure wb is new gw [bit] generic map (n => 1);
begin
  p : process (s) is
  begin
    wb('0');
    wi(1);
  end process p;
end architecture a;
