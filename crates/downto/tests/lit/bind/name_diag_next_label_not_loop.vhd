-- The label in a next statement shall denote a loop statement (LRM 10.11);
-- the label of an enclosing block is the wrong kind.
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 42..43 e -> work.e@entity
-- CHECK-NEXT: 143..146 blk -> work.e(a).blk@label
-- CHECK-NEXT: e.vhd:143..146: error[DT0218]: blk denotes label blk, not a loop label
-- CHECK-NOT: error
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
begin
  blk : block is
  begin
    process is
    begin
      for i in 0 to 1 loop
        next blk;
      end loop;
      wait;
    end process;
  end block;
end architecture;
