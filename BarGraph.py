max_bar_height = 65

data = [
    (0,0,281),
    (45,3,5),
    (74,11,5),
    (36,21,16),
    (38,2,25),
    (91,14,0),
    (143,84,171),
    (42,427,0),
    (25,91,6),
    (125,581,109),
    (60,49,89),
    (43,187,56),
    (111,0,5),
]
max_value = max(sum(v) for v in data)
unit_width = max_value/max_bar_height


chart = [
    f'Day {day:2} | ' +
    '█'*round(value[0]/unit_width) +
    '|' +
    '█'*(round(sum(value)/unit_width) - round(value[0]/unit_width) - round(value[2]/unit_width)) +
    '|' +
    '█'*round(value[2]/unit_width) +
    f' {sum(value)}\n'
    for (day, value)
    in enumerate(data)
    ]

print('```\n' + ''.join(chart) + '```')
