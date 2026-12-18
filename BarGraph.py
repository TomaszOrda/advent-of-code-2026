max_bar_height = 65

data = [
    (0,0,0),
    (0,0,0),
    (0,0,0),
    (0,0,0),
    (0,0,0),
    (0,0,0),
    (0,0,0),
    (0,0,0),
    (0,0,0),
    (0,0,0),
    (0,0,0),
    (0,0,0),
    (0,0,0),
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
