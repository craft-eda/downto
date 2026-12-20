library ieee;
use ieee.std_logic_1164.all;

entity id_alloc is
  port (
    clk : in  std_ulogic;
    req : in  std_ulogic;
    id  : out natural
  );
end entity id_alloc;

architecture behav of id_alloc is
  type id_pool is protected
    impure function grab return natural;
  end protected id_pool;

  type id_pool is protected body
    variable next_id : natural := 0;
    impure function grab return natural is
    begin
      next_id := next_id + 1;
      return next_id;
    end function;
  end protected body id_pool;

  shared variable pool : id_pool;

  function successor(base : natural) return natural is
  begin
    return pool.grab;
  end function;
begin
  serve : process (clk) is
  begin
    if rising_edge(clk) and req = '1' then
      id <= successor(pool.grab);
    end if;
  end process serve;
end architecture behav;
