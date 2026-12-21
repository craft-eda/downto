-- The implicit signal GUARD of a guarded block has no source (LRM 11.2): no
-- signal assignment drives it, and it is the actual of no out or inout
-- signal parameter and of no port whose mode is out, inout, buffer or
-- linkage (LRM 14.7.2, 6.4.2.3). NVC 1.23.1 rejects the two assignments only;
-- GHDL 6.1.0 rejects the assignments and the procedure calls but not the
-- port map.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- CHECK: t.vhd:326..340: error[DT0373]: guard is the implicit signal GUARD of a block, which has no source, so no signal assignment may drive it (LRM 11.2, 14.7.2)
-- CHECK-NEXT: t.vhd:369..384: error[DT0373]: guard is the implicit signal GUARD of a block, which has no source, so no signal assignment may drive it (LRM 11.2, 14.7.2)
-- CHECK-NEXT: t.vhd:397..402: error[DT0373]: guard is the implicit signal GUARD of a block, which has no source, so it cannot be the actual for signal parameter x of mode out (LRM 11.2, 14.7.2)
-- CHECK-NEXT: t.vhd:449..454: error[DT0373]: guard is the implicit signal GUARD of a block, which has no source, so it cannot be the actual for signal parameter x of mode out (LRM 11.2, 14.7.2)
-- CHECK-NEXT: t.vhd:497..502: error[DT0373]: guard is the implicit signal GUARD of a block, which has no source, so it cannot be the actual of port o of mode out (LRM 11.2, 6.4.2.3)
-- CHECK-NOT: error
-- FILE: t.vhd
entity sub is
  port (o : out boolean);
end;
architecture a of sub is
begin
end;
entity e is
end;
architecture a of e is
  signal s : bit;
  procedure drive (signal x : out boolean) is
  begin
    x <= true;
  end procedure;
begin
  b : block (s = '1')
  begin
    -- Each of these would give the implicit GUARD a source.
    guard <= true;
    process
    begin
      guard <= false;
      drive(guard);
      wait;
    end process;
    drive(x => guard);
    u1 : entity work.sub port map (o => guard);
  end block;
end;
