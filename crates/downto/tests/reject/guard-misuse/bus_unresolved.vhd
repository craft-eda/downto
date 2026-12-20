entity irq_collector is
  port (
    en0, en1 : in  bit;
    req0, req1 : in bit;
    irq      : out bit
  );
end entity irq_collector;

architecture rtl of irq_collector is
  type bit_list is array (natural range <>) of bit;
  function any_set(drivers : bit_list) return bit is
  begin
    for i in drivers'range loop
      if drivers(i) = '1' then
        return '1';
      end if;
    end loop;
    return '0';
  end function;
  subtype wired_bit is any_set bit;

  signal irq_line : bit bus;
begin
  src0 : block (en0 = '1') is
  begin
    irq_line <= guarded req0;
  end block src0;

  src1 : block (en1 = '1') is
  begin
    irq_line <= guarded req1;
  end block src1;

  irq <= irq_line;
end architecture rtl;
