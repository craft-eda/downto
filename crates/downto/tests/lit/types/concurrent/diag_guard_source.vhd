-- The implicit signal GUARD of a guarded block has no source (LRM 11.2): no
-- signal assignment drives it, force and release included, as each defines
-- a driver in its process (LRM 14.7.2, 10.5.2.1), and it is the actual of
-- no out or inout signal parameter and of no port whose mode is out,
-- inout, buffer or linkage (LRM 6.4.2.3). NVC 1.23.1 rejects the four
-- assignments only; GHDL 6.1.0 rejects all but the port map.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- CHECK: t.vhd:414..428: error[DT0373]: guard is the implicit signal GUARD of a block, which has no source, so a signal assignment cannot target it (LRM 11.2, 14.7.2)
-- CHECK-NEXT: t.vhd:457..472: error[DT0373]: guard is the implicit signal GUARD of a block, which has no source, so a signal assignment cannot target it (LRM 11.2, 14.7.2)
-- CHECK-NEXT: t.vhd:485..490: error[DT0373]: guard is the implicit signal GUARD of a block, which has no source, so it cannot be the actual for signal parameter x of mode out (LRM 11.2, 14.7.2)
-- CHECK-NEXT: t.vhd:504..509: error[DT0373]: guard is the implicit signal GUARD of a block, which has no source, so it cannot be the actual for signal parameter x of mode inout (LRM 11.2, 14.7.2)
-- CHECK-NEXT: t.vhd:518..538: error[DT0373]: guard is the implicit signal GUARD of a block, which has no source, so a force assignment cannot target it (LRM 11.2, 14.7.2)
-- CHECK-NEXT: t.vhd:545..562: error[DT0373]: guard is the implicit signal GUARD of a block, which has no source, so a release assignment cannot target it (LRM 11.2, 14.7.2)
-- CHECK-NEXT: t.vhd:607..612: error[DT0373]: guard is the implicit signal GUARD of a block, which has no source, so it cannot be the actual for signal parameter x of mode out (LRM 11.2, 14.7.2)
-- CHECK-NEXT: t.vhd:655..660: error[DT0373]: guard is the implicit signal GUARD of a block, which has no source, so it cannot be the actual of port o of mode out (LRM 11.2, 6.4.2.3)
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
  procedure flip (signal x : inout boolean) is
  begin
    x <= not x;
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
      flip(guard);
      guard <= force true;
      guard <= release;
      wait;
    end process;
    drive(x => guard);
    u1 : entity work.sub port map (o => guard);
  end block;
end;
