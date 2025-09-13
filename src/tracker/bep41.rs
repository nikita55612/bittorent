// Типы опционов
// Полный список определенных в настоящее время опций выглядит следующим образом:

// EndOfOptions : <Option-Type 0x0>
// Особый случай опции с фиксированной длиной в один байт. За ней не следует поле длины или связанные данные. Эта опция указывает на необходимость остановки анализа опции. Использование этой опции необязательно; анализ опции продолжается до тех пор, пока не будет достигнут конец пакета или не встретится опция EndOfOptions , в зависимости от того, что произойдет раньше.
// NOP : <Тип_опции 0x1>
// Особый случай опции с фиксированной длиной в один байт. За ней не следует поле длины или связанные данные. NOP не влияет на разбор опции. Он используется только в том случае, если в будущем потребуется необязательное заполнение.
// URLData : <Тип параметра 0x2> , <Байт длины> , <Данные URL переменной длины>
// Параметр переменной длины, за которым следуют байт длины и данные переменной длины . Поле данных содержит объединённые части PATH и QUERY URL-адреса UDP-трекера. Если этот параметр встречается несколько раз, поля данных объединяются. Это позволяет клиентам отправлять строки PATH и QUERY длиной более 255 байт, разбиваемые на блоки длиной не более 255 байт.

// BEP 41
// pub struct Bep41Option {
//     r#type: u8,
//     data: Option<Vec<u8>>,
// }

// impl Bep41Option {
//     pub fn new(r#type: u8, data: Option<Vec<u8>>) -> Self {
//         Self { r#type, data }
//     }

//     /// Write bep 41 option bytes into the given writer.
//     pub fn write_bytes<W: IoWrite>(&self, mut writer: W) -> Result<()> {
// 		writer.write_all(&[self.r#type, ])

//         Ok(())
//     }

//     /// Get total length of bep 41 option in bytes.
//     pub fn write_len(&self) -> usize {
//         1 + 1 + self.data_len()
//     }

//     fn data_len(&self) -> usize {
//         self.data.as_ref().map_or(0, |d| d.len())
//     }
// }

const END_OF_OPTIONS_OPTION_TYPE: u8 = 0x00;
const NOP_OPTION_TYPE: u8 = 0x01;
const URL_DATA_OPTION_TYPE: u8 = 0x02;

/// Построить байты BEP-41 для опции URLData.
///
/// path_query — строка вида "/dir?a=1&b=2" (PATH + QUERY без протокола/хоста)
/// add_padding — выравнивание NOP до 4-байтной границы
/// add_end     — добавлять EndOfOptions в конце
/// debug_print — печатать отладочную информацию (hex + текст)
pub fn build_bep41_url_data_full(path_query: &[u8], add_padding: bool, add_end: bool) -> Vec<u8> {
    let mut bytes = Vec::new();
    let mut offset = 0;

    // Разбиваем строку на блоки по 255 байт
    while offset < path_query.len() {
        let chunk_len = (path_query.len() - offset).min(255);
        bytes.push(URL_DATA_OPTION_TYPE);
        bytes.push(chunk_len as u8);
        bytes.extend_from_slice(&path_query[offset..offset + chunk_len]);
        offset += chunk_len;
    }

    // Выравнивание до 4 байт NOP-ами
    if add_padding {
        while bytes.len() % 4 != 0 {
            bytes.push(NOP_OPTION_TYPE);
        }
    }

    // EndOfOptions (0x00)
    if add_end {
        bytes.push(END_OF_OPTIONS_OPTION_TYPE);
    }

    bytes
}
