-- A call that typing rejects is reported there (DT0315). The wait rules
-- do not follow it into the ordinary procedure its name denotes, ow; a
-- procedure instance, wi, is followed whatever typing made of the call,
-- since its name denotes that one procedure (LRM 4.4, 10.2, 11.3). NVC
-- 1.23.1 and GHDL 6.1.0 reject both calls for their actual.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:334..341: error[DT0315]: no visible procedure ow accepts universal_real
-- CHECK-NEXT: t.vhd:392..399: error[DT0315]: no visible procedure wi accepts universal_real
-- CHECK-NEXT: t.vhd:392..400: error[DT0338]: procedure wi, through procedure gw, contains a wait statement, which cannot be executed in a process with a sensitivity list (LRM 11.3)
-- CHECK-NOT: error
-- FILE: t.vhd
entity w3 is end;
architecture a of w3 is
  signal s : bit;
  procedure ow(x : integer) is
  begin
    wait for 1 ns;
  end procedure;
  procedure gw generic (n : natural) parameter (x : integer) is
  begin
    wait for n * 1 ns;
  end procedure;
  procedure wi is new gw generic map (n => 1);
begin
  p1 : process (s) is
  begin
    ow(1.5);
  end process;
  p2 : process (s) is
  begin
    wi(1.5);
  end process;
end;
