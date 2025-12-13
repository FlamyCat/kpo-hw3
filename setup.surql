-- Файл для инициализации БД (применения схемы)
DEFINE NAMESPACE IF NOT EXISTS kpo;
USE NAMESPACE kpo;

DEFINE DATABASE IF NOT EXISTS kpo;
USE DATABASE kpo;

DEFINE TABLE submitted_to TYPE RELATION IN submission OUT assignment ENFORCED;
DEFINE TABLE authored TYPE RELATION IN student OUT submission ENFORCED;
DEFINE TABLE copies TYPE RELATION IN submission OUT submission ENFORCED;