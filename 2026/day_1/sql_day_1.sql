/*
Use the following to set up the table, replacing with your input file location:

sqlite> create table test(line TEXT);
sqlite> .separator ","
sqlite> .import inputs/day_1_input.txt test
*/
with counted as (
        select cast(line as INTEGER) id, count(*) total
        from test
        group by 1
),
part_1 as (
        select id
        from counted
        order by total desc
        limit 3
),
part_2 as (
        select id
        from counted
        order by total
        limit 3
)

select 'part1' name, round(exp(sum(ln(part_1.id)))) solution
from part_1
union
select 'part2' name, round(exp(sum(ln(part_2.id)))) solution
from part_2;
