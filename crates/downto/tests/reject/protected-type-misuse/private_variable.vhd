package credit_pkg is
  type credit_pool is protected
    procedure take(amount : positive);
    procedure give(amount : positive);
    impure function available return natural;
  end protected credit_pool;
end package credit_pkg;

package body credit_pkg is
  type credit_pool is protected body
    variable credits : natural := 16;
    procedure take(amount : positive) is
    begin
      credits := credits - amount;
    end procedure;
    procedure give(amount : positive) is
    begin
      credits := credits + amount;
    end procedure;
    impure function available return natural is
    begin
      return credits;
    end function;
  end protected body credit_pool;
end package body credit_pkg;

use work.credit_pkg.all;

entity flow_ctrl is
end entity flow_ctrl;

architecture sim of flow_ctrl is
  shared variable pool : credit_pool;
begin
  sender : process is
  begin
    for burst in 1 to 3 loop
      pool.take(burst);
    end loop;
    report "credits left: " & integer'image(pool.credits);
    wait;
  end process sender;
end architecture sim;
