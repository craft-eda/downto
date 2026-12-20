architecture a of e is
begin
  process begin
    l: loop
      exit when done;
      next l when done;
    end loop;
  end process;
end;
-- A condition that is a bare name follows `when`; only a name before `when`
-- is the loop label.
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK: ExitStatement@{{[0-9.]+}}
-- CHECK-NEXT: Exit@{{[0-9.]+}} exit
-- CHECK-NEXT: When@{{[0-9.]+}} when
-- CHECK-NEXT: SimpleName@{{[0-9.]+}}
-- CHECK-NEXT: Identifier@{{[0-9.]+}} done
-- CHECK-NEXT: Semicolon@{{[0-9.]+}} ;
-- CHECK-NEXT: NextStatement@{{[0-9.]+}}
-- CHECK-NEXT: Next@{{[0-9.]+}} next
-- CHECK-NEXT: SimpleName@{{[0-9.]+}}
-- CHECK-NEXT: Identifier@{{[0-9.]+}} l
-- CHECK-NEXT: When@{{[0-9.]+}} when
-- CHECK-NEXT: SimpleName@{{[0-9.]+}}
-- CHECK-NEXT: Identifier@{{[0-9.]+}} done
-- CHECK-NEXT: Semicolon@{{[0-9.]+}} ;
